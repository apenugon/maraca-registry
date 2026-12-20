port module Main exposing (main)

import Api
import Browser
import Browser.Navigation as Nav
import Html
import Types exposing (..)
import Url
import Views exposing (view)


port copyToClipboard : String -> Cmd msg


port copyDone : (Bool -> msg) -> Sub msg


port saveSession : String -> Cmd msg


main : Program String Model Msg
main =
    Browser.application
        { init = init
        , view = viewDocument
        , update = update
        , subscriptions = \_ -> copyDone CopyDone
        , onUrlChange = UrlChanged
        , onUrlRequest = ClickedLink
        }


viewDocument : Model -> Browser.Document Msg
viewDocument model =
    case model of
        Loading _ ->
            { title = "maraca.dev — Rattle Package & Proof Registry"
            , body = [ Html.text "Loading maraca.dev..." ]
            }

        LoadFailed _ _ ->
            { title = "maraca.dev — Rattle Package & Proof Registry"
            , body = [ Html.text "Failed to load registry." ]
            }

        Ready _ data ->
            { title =
                case data.route of
                    Home ->
                        "maraca.dev — The Rattle Package & Proof Registry"

                    SeedsList ->
                        "Seeds — maraca.dev"

                    Programs ->
                        "Programs — maraca.dev"

                    Roots ->
                        "AnTT Roots — maraca.dev"

                    World ->
                        "Rewrite the World in Rattle — maraca.dev"

                    SeedDetail name ->
                        name ++ " — maraca.dev"

                    Toolchains ->
                        "Toolchains — maraca.dev"

                    QuickStart ->
                        "Getting Started — maraca.dev"

                    Account ->
                        "Account & API Tokens — maraca.dev"
            , body = [ view data ]
            }



-- INIT


init : String -> Url.Url -> Nav.Key -> ( Model, Cmd Msg )
init savedSession url key =
    let
        route =
            parseRoute url

        maybeSession =
            if String.isEmpty (String.trim savedSession) then
                Nothing

            else
                Just (String.trim savedSession)

        initialData =
            let
                d =
                    emptyData route
            in
            { d | sessionToken = maybeSession }

        authCmds =
            case maybeSession of
                Just tok ->
                    [ Api.fetchMe tok GotMe
                    , Api.fetchTokens tok GotTokens
                    ]

                Nothing ->
                    []
    in
    ( Ready key initialData
    , Cmd.batch
        ([ Api.fetchHealth GotHealth
         , Api.fetchSeeds "" False Nothing Nothing ByDownloads GotAllPackages
         , fetchForRoute route "" False Nothing ByDownloads
         , Api.fetchToolchains GotToolchains
         , Api.fetchWorld GotWorld
         , loadDetail route
         ]
            ++ authCmds
        )
    )


kindForRoute : Route -> Maybe String
kindForRoute route =
    case route of
        Roots ->
            Just "root"

        Programs ->
            Just "bin"

        SeedsList ->
            Just "lib"

        _ ->
            Nothing


fetchForRoute : Route -> String -> Bool -> Maybe String -> SortKey -> Cmd Msg
fetchForRoute route q verifiedOnly keyword sort =
    Api.fetchSeeds q verifiedOnly keyword (kindForRoute route) sort GotSeeds


parseRoute : Url.Url -> Route
parseRoute url =
    let
        raw =
            case url.fragment of
                Just frag ->
                    if String.isEmpty frag then
                        url.path

                    else
                        frag

                Nothing ->
                    url.path

        cleaned =
            raw
                |> String.trim
                |> String.split "/"
                |> List.filter (\s -> not (String.isEmpty s))
    in
    case cleaned of
        [] ->
            Home

        [ "seeds" ] ->
            SeedsList

        [ "programs" ] ->
            Programs

        [ "roots" ] ->
            Roots

        [ "world" ] ->
            World

        [ "rewritetheworld" ] ->
            World

        [ "toolchains" ] ->
            Toolchains

        [ "quickstart" ] ->
            QuickStart

        [ "docs" ] ->
            QuickStart

        [ "login" ] ->
            Account

        [ "register" ] ->
            Account

        [ "tokens" ] ->
            Account

        [ "account" ] ->
            Account

        [ "seeds", name ] ->
            SeedDetail name

        [ "seed", name ] ->
            SeedDetail name

        _ ->
            Home


loadDetail : Route -> Cmd Msg
loadDetail route =
    case route of
        SeedDetail name ->
            Cmd.batch
                [ Api.fetchSeedDetail name GotSeedDetail
                , Api.fetchSeedInterface name GotSeedInterface
                , Api.fetchSeedBenchmarks name GotSeedBenchmarks
                ]

        _ ->
            Cmd.none



-- UPDATE


update : Msg -> Model -> ( Model, Cmd Msg )
update msg model =
    case model of
        Loading key ->
            readyUpdate key msg (emptyData Home)

        LoadFailed key err ->
            ( LoadFailed key err, Cmd.none )

        Ready key data ->
            readyUpdate key msg data


emptyData : Route -> Data
emptyData route =
    { route = route
    , health = placeholderHealth
    , allPackages = []
    , seeds = []
    , seedsTotal = 0
    , query = ""
    , verifiedOnly = False
    , zeroAxiomsOnly = False
    , keyword = Nothing
    , sort = ByDownloads
    , seedDetail = detailFor route
    , seedInterface = Nothing
    , seedBenchmarks = []
    , detailTab = TabReadme
    , toolchains = []
    , copiedCmd = Nothing
    , seedRequest = 0
    , sessionToken = Nothing
    , currentUser = Nothing
    , authTab = AuthLogin
    , authUsername = ""
    , authEmail = ""
    , authPassword = ""
    , authBusy = False
    , authError = Nothing
    , apiTokens = []
    , newTokenName = ""
    , createdToken = Nothing
    , tokenError = Nothing
    , tokenBusy = False
    , worldData = Nothing
    , worldCategory = "all"
    , worldStatusFilter = "all"
    , worldTierFilter = "all"
    , worldQuery = ""
    , bountyFormOpen = False
    , bountyName = ""
    , bountyCategory = "browser"
    , bountyTier = "moonshot"
    , bountyReplaces = ""
    , bountyCves = ""
    , bountyWhy = ""
    , bountyAuthor = ""
    , bountyBusy = False
    , bountyError = Nothing
    , bountySuccess = Nothing
    }


placeholderHealth : Health
placeholderHealth =
    Health "ok" 0 0 0 0 0 0 0 0


detailFor : Route -> SeedStatus
detailFor route =
    case route of
        SeedDetail _ ->
            DetailLoading

        _ ->
            NotRequested


readyUpdate : Nav.Key -> Msg -> Data -> ( Model, Cmd Msg )
readyUpdate key msg data =
    case msg of
        NoOp ->
            ( Ready key data, Cmd.none )

        UrlChanged url ->
            let
                route =
                    parseRoute url
            in
            ( Ready key { data | route = route, detailTab = TabReadme, seedDetail = detailFor route, seedInterface = Nothing, seedBenchmarks = [] }
            , Cmd.batch
                [ loadDetail route
                , case route of
                    SeedsList ->
                        fetchForRoute SeedsList data.query data.verifiedOnly data.keyword data.sort

                    Programs ->
                        fetchForRoute Programs data.query data.verifiedOnly data.keyword data.sort

                    Roots ->
                        fetchForRoute Roots data.query data.verifiedOnly data.keyword data.sort

                    _ ->
                        Cmd.none
                ]
            )

        ClickedLink request ->
            case request of
                Browser.Internal url ->
                    if String.startsWith "/api/" url.path then
                        ( Ready key data, Nav.load (Url.toString url) )

                    else
                        ( Ready key data, Nav.pushUrl key (Url.toString url) )

                Browser.External url ->
                    ( Ready key data, Nav.load url )

        NavigateTo route ->
            let
                keepQuery =
                    case route of
                        SeedsList ->
                            data.query

                        Programs ->
                            data.query

                        Roots ->
                            data.query

                        _ ->
                            ""
            in
            ( Ready key
                { data
                    | route = route
                    , query = keepQuery
                    , keyword = Nothing
                    , detailTab = TabReadme
                    , seedDetail = detailFor route
                    , seedInterface = Nothing
                    , seedBenchmarks = []
                }
            , Cmd.batch
                [ loadDetail route
                , Nav.pushUrl key (Views.routeToHash route)
                , case route of
                    SeedsList ->
                        fetchForRoute SeedsList keepQuery data.verifiedOnly Nothing data.sort

                    Programs ->
                        fetchForRoute Programs keepQuery data.verifiedOnly Nothing data.sort

                    Roots ->
                        fetchForRoute Roots keepQuery data.verifiedOnly Nothing data.sort

                    _ ->
                        Cmd.none
                ]
            )

        FilterByKeyword targetRoute kw ->
            ( Ready key
                { data
                    | route = targetRoute
                    , keyword = Just kw
                    , query = ""
                }
            , Cmd.batch
                [ Nav.pushUrl key (Views.routeToHash targetRoute)
                , fetchForRoute targetRoute "" data.verifiedOnly (Just kw) data.sort
                ]
            )

        GotHealth (Ok health) ->
            ( Ready key { data | health = health }, Cmd.none )

        GotHealth (Err _) ->
            ( Ready key data, Cmd.none )

        GotAllPackages (Ok resp) ->
            ( Ready key { data | allPackages = resp.seeds }, Cmd.none )

        GotAllPackages (Err _) ->
            ( Ready key data, Cmd.none )

        GotSeeds (Ok resp) ->
            ( Ready key { data | seeds = resp.seeds, seedsTotal = resp.total }, Cmd.none )

        GotSeeds (Err _) ->
            ( Ready key data, Cmd.none )

        GotSeedDetail (Ok detail) ->
            ( Ready key { data | seedDetail = Loaded detail }, Cmd.none )

        GotSeedDetail (Err err) ->
            ( Ready key { data | seedDetail = DetailFailed err }, Cmd.none )

        GotSeedInterface (Ok iface) ->
            ( Ready key { data | seedInterface = Just iface }, Cmd.none )

        GotSeedInterface (Err _) ->
            ( Ready key { data | seedInterface = Nothing }, Cmd.none )

        GotSeedBenchmarks (Ok resp) ->
            ( Ready key { data | seedBenchmarks = resp.benchmarks }, Cmd.none )

        GotSeedBenchmarks (Err _) ->
            ( Ready key { data | seedBenchmarks = [] }, Cmd.none )

        GotToolchains (Ok resp) ->
            ( Ready key { data | toolchains = resp.toolchains }, Cmd.none )

        GotToolchains (Err _) ->
            ( Ready key data, Cmd.none )

        QueryChanged q ->
            let
                targetRoute =
                    case data.route of
                        Roots ->
                            Roots

                        Programs ->
                            Programs

                        SeedsList ->
                            SeedsList

                        _ ->
                            if String.isEmpty (String.trim q) then
                                data.route

                            else
                                SeedsList
            in
            ( Ready key { data | route = targetRoute, query = q, seedRequest = data.seedRequest + 1 }
            , Cmd.batch
                [ if targetRoute /= data.route then
                    Nav.pushUrl key (Views.routeToHash targetRoute)

                  else
                    Cmd.none
                , fetchForRoute targetRoute q data.verifiedOnly data.keyword data.sort
                ]
            )

        SubmitSearch ->
            let
                targetRoute =
                    case data.route of
                        Roots ->
                            Roots

                        Programs ->
                            Programs

                        _ ->
                            SeedsList
            in
            ( Ready key { data | route = targetRoute }
            , Cmd.batch
                [ Nav.pushUrl key (Views.routeToHash targetRoute)
                , fetchForRoute targetRoute data.query data.verifiedOnly data.keyword data.sort
                ]
            )

        ToggleVerifiedOnly ->
            let
                v =
                    not data.verifiedOnly
            in
            ( Ready key { data | verifiedOnly = v, seedRequest = data.seedRequest + 1 }
            , fetchForRoute data.route data.query v data.keyword data.sort
            )

        ToggleZeroAxiomsOnly ->
            ( Ready key { data | zeroAxiomsOnly = not data.zeroAxiomsOnly }
            , Cmd.none
            )

        KeywordChanged kw ->
            ( Ready key { data | keyword = kw, seedRequest = data.seedRequest + 1 }
            , fetchForRoute data.route data.query data.verifiedOnly kw data.sort
            )

        SortChanged s ->
            ( Ready key { data | sort = s, seedRequest = data.seedRequest + 1 }
            , fetchForRoute data.route data.query data.verifiedOnly data.keyword s
            )

        SelectDetailTab tab ->
            ( Ready key { data | detailTab = tab }, Cmd.none )

        CopyInstall cmd ->
            ( Ready key { data | copiedCmd = Just cmd }, copyToClipboard cmd )

        CopyDone _ ->
            ( Ready key data, Cmd.none )

        SelectAuthTab tab ->
            ( Ready key { data | authTab = tab, authError = Nothing }, Cmd.none )

        AuthUsernameChanged s ->
            ( Ready key { data | authUsername = s }, Cmd.none )

        AuthEmailChanged s ->
            ( Ready key { data | authEmail = s }, Cmd.none )

        AuthPasswordChanged s ->
            ( Ready key { data | authPassword = s }, Cmd.none )

        SubmitAuth ->
            let
                cmd =
                    case data.authTab of
                        AuthLogin ->
                            Api.loginUser data.authUsername data.authPassword GotAuthResult

                        AuthRegister ->
                            Api.registerUser data.authUsername data.authEmail data.authPassword GotAuthResult
            in
            ( Ready key { data | authBusy = True, authError = Nothing }, cmd )

        GotAuthResult (Ok resp) ->
            let
                tok =
                    resp.session_token
            in
            ( Ready key
                { data
                    | sessionToken = Just tok
                    , authBusy = False
                    , authError = Nothing
                    , authPassword = ""
                    , createdToken = Nothing
                }
            , Cmd.batch
                [ saveSession tok
                , Api.fetchMe tok GotMe
                , Api.fetchTokens tok GotTokens
                ]
            )

        GotAuthResult (Err err) ->
            ( Ready key { data | authBusy = False, authError = Just err }, Cmd.none )

        GotMe (Ok profile) ->
            ( Ready key { data | currentUser = Just profile }, Cmd.none )

        GotMe (Err _) ->
            -- Expired/invalid saved session: clear silently.
            ( Ready key { data | sessionToken = Nothing, currentUser = Nothing, apiTokens = [] }
            , saveSession ""
            )

        ClickLogout ->
            let
                logoutCmd =
                    case data.sessionToken of
                        Just tok ->
                            Api.logoutUser tok GotLogout

                        Nothing ->
                            Cmd.none
            in
            ( Ready key
                { data
                    | sessionToken = Nothing
                    , currentUser = Nothing
                    , apiTokens = []
                    , createdToken = Nothing
                    , tokenError = Nothing
                }
            , Cmd.batch [ saveSession "", logoutCmd ]
            )

        GotLogout _ ->
            ( Ready key data, Cmd.none )

        GotTokens (Ok toks) ->
            ( Ready key { data | apiTokens = toks }, Cmd.none )

        GotTokens (Err _) ->
            ( Ready key data, Cmd.none )

        NewTokenNameChanged s ->
            ( Ready key { data | newTokenName = s }, Cmd.none )

        SubmitCreateToken ->
            case data.sessionToken of
                Just tok ->
                    if String.isEmpty (String.trim data.newTokenName) then
                        ( Ready key { data | tokenError = Just "Please enter a name for this token (e.g. laptop or ci)." }
                        , Cmd.none
                        )

                    else
                        ( Ready key { data | tokenBusy = True, tokenError = Nothing }
                        , Api.createApiToken tok (String.trim data.newTokenName) GotCreatedToken
                        )

                Nothing ->
                    ( Ready key { data | tokenError = Just "Please sign in first." }, Cmd.none )

        GotCreatedToken (Ok created) ->
            let
                refreshCmd =
                    case data.sessionToken of
                        Just tok ->
                            Cmd.batch [ Api.fetchTokens tok GotTokens, Api.fetchMe tok GotMe ]

                        Nothing ->
                            Cmd.none
            in
            ( Ready key
                { data
                    | tokenBusy = False
                    , tokenError = Nothing
                    , newTokenName = ""
                    , createdToken = Just created
                }
            , refreshCmd
            )

        GotCreatedToken (Err err) ->
            ( Ready key { data | tokenBusy = False, tokenError = Just err }, Cmd.none )

        ClickRevokeToken id ->
            case data.sessionToken of
                Just tok ->
                    ( Ready key { data | tokenBusy = True, tokenError = Nothing }
                    , Api.revokeApiToken tok id GotRevokeToken
                    )

                Nothing ->
                    ( Ready key data, Cmd.none )

        GotRevokeToken (Ok _) ->
            let
                refreshCmd =
                    case data.sessionToken of
                        Just tok ->
                            Cmd.batch [ Api.fetchTokens tok GotTokens, Api.fetchMe tok GotMe ]

                        Nothing ->
                            Cmd.none
            in
            ( Ready key { data | tokenBusy = False, tokenError = Nothing }, refreshCmd )

        GotRevokeToken (Err err) ->
            ( Ready key { data | tokenBusy = False, tokenError = Just err }, Cmd.none )

        ClickDeleteSeed seedName ->
            case data.sessionToken of
                Just tok ->
                    ( Ready key { data | tokenBusy = True, tokenError = Nothing }
                    , Api.deleteSeed tok seedName GotDeleteSeed
                    )

                Nothing ->
                    ( Ready key data, Cmd.none )

        GotDeleteSeed (Ok _) ->
            let
                refreshCmd =
                    case data.sessionToken of
                        Just tok ->
                            Cmd.batch
                                [ Api.fetchMe tok GotMe
                                , Api.fetchHealth GotHealth
                                , Api.fetchSeeds "" False Nothing Nothing ByDownloads GotAllPackages
                                ]

                        Nothing ->
                            Cmd.none
            in
            ( Ready key { data | tokenBusy = False, tokenError = Nothing }, refreshCmd )

        GotDeleteSeed (Err err) ->
            ( Ready key { data | tokenBusy = False, tokenError = Just err }, Cmd.none )

        GotWorld (Ok w) ->
            ( Ready key { data | worldData = Just w }, Cmd.none )

        GotWorld (Err _) ->
            ( Ready key data, Cmd.none )

        WorldCategoryChanged cat ->
            ( Ready key { data | worldCategory = cat }, Cmd.none )

        WorldStatusChanged st ->
            ( Ready key { data | worldStatusFilter = st }, Cmd.none )

        WorldTierChanged tier ->
            ( Ready key { data | worldTierFilter = tier }, Cmd.none )

        WorldQueryChanged q ->
            ( Ready key { data | worldQuery = q }, Cmd.none )

        ToggleBountyForm ->
            ( Ready key { data | bountyFormOpen = not data.bountyFormOpen, bountyError = Nothing, bountySuccess = Nothing }
            , Cmd.none
            )

        BountyNameChanged v ->
            ( Ready key { data | bountyName = v }, Cmd.none )

        BountyCategoryChanged v ->
            ( Ready key { data | bountyCategory = v }, Cmd.none )

        BountyTierChanged v ->
            ( Ready key { data | bountyTier = v }, Cmd.none )

        BountyReplacesChanged v ->
            ( Ready key { data | bountyReplaces = v }, Cmd.none )

        BountyCvesChanged v ->
            ( Ready key { data | bountyCves = v }, Cmd.none )

        BountyWhyChanged v ->
            ( Ready key { data | bountyWhy = v }, Cmd.none )

        BountyAuthorChanged v ->
            ( Ready key { data | bountyAuthor = v }, Cmd.none )

        SubmitBounty ->
            let
                cvesList =
                    data.bountyCves
                        |> String.split ","
                        |> List.map String.trim
                        |> List.filter (\s -> not (String.isEmpty s))
            in
            ( Ready key { data | bountyBusy = True, bountyError = Nothing, bountySuccess = Nothing }
            , Api.createWorldTarget data.sessionToken
                { name = data.bountyName
                , category = data.bountyCategory
                , tier = data.bountyTier
                , replaces = data.bountyReplaces
                , cves = cvesList
                , why = data.bountyWhy
                , submittedBy = data.bountyAuthor
                }
                GotBountyCreated
            )

        GotBountyCreated (Ok newId) ->
            ( Ready key
                { data
                    | bountyBusy = False
                    , bountyFormOpen = False
                    , bountyName = ""
                    , bountyReplaces = ""
                    , bountyCves = ""
                    , bountyWhy = ""
                    , bountyError = Nothing
                    , bountySuccess = Just ("Added bounty `" ++ newId ++ "`! Agent URL: https://maraca.dev/world/bounties/" ++ newId ++ "/prompt.md")
                }
            , Api.fetchWorld GotWorld
            )

        GotBountyCreated (Err err) ->
            ( Ready key { data | bountyBusy = False, bountyError = Just err }, Cmd.none )

        UpvoteBounty id ->
            ( Ready key data, Api.upvoteWorldTarget id GotBountyUpvoted )

        GotBountyUpvoted (Ok ( id, count )) ->
            let
                updatedWorld =
                    Maybe.map
                        (\w ->
                            { w
                                | targets =
                                    List.map
                                        (\t ->
                                            if t.id == id then
                                                { t | upvotes = count }

                                            else
                                                t
                                        )
                                        w.targets
                            }
                        )
                        data.worldData
            in
            ( Ready key { data | worldData = updatedWorld }, Cmd.none )

        GotBountyUpvoted (Err _) ->
            ( Ready key data, Cmd.none )
