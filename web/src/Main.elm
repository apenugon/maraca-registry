port module Main exposing (main)

import Api
import Browser
import Browser.Navigation as Nav
import Html
import Http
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

                    Rankings ->
                        "Quality Score Rankings — maraca.dev"

                    Benchmarks ->
                        "Speed Benchmarks — maraca.dev"

                    Programs ->
                        "Programs — maraca.dev"

                    Roots ->
                        "AnTT Roots — maraca.dev"

                    Crater ->
                        "Ecosystem Crater Dashboard — maraca.dev"

                    Gold ->
                        "Gold Standard Top 50 — maraca.dev"

                    AdvisoriesPage ->
                        "Security Advisories — maraca.dev"

                    SeedDetail name ->
                        name ++ " — maraca.dev"

                    Toolchains ->
                        "Toolchains — maraca.dev"

                    TransparencyLog ->
                        "Signed Transparency Log — maraca.dev"

                    QuickStart ->
                        "Getting Started — maraca.dev"

                    Account ->
                        "Account & API Tokens — maraca.dev"

                    BuilderRoute _ ->
                        "Stack Builder — maraca.dev"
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

        initialSort =
            if route == Rankings then
                ByScore

            else
                ByDownloads

        initialData =
            let
                d =
                    emptyData route
            in
            { d
                | sessionToken = maybeSession
                , sort = initialSort
                , detailTab = currentTab url
                , diffFrom = paramValueOf url "from"
                , diffTo = paramValueOf url "to"
                }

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
         , fetchForRoute route "" False Nothing initialSort
         , Api.fetchToolchains GotToolchains
         , Api.fetchTransparencyLog GotTransparencyLog
         , Api.fetchBenchmarkLeaderboard GotLeaderboard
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
        pathWithQuery =
            url.path ++ Maybe.withDefault "" (Maybe.map (\q -> "?" ++ q) url.query)

        raw =
            case url.fragment of
                Just frag ->
                    if String.isEmpty frag then
                        pathWithQuery

                    else
                        frag

                Nothing ->
                    pathWithQuery

        cleaned =
            raw
                |> String.trim
                |> String.split "?"
                |> List.head
                |> Maybe.withDefault ""
                |> String.split "/"
                |> List.filter (\s -> not (String.isEmpty s))
    in
    case cleaned of
        [] ->
            Home

        [ "seeds" ] ->
            SeedsList

        [ "rankings" ] ->
            Rankings

        [ "benchmarks" ] ->
            Benchmarks

        [ "programs" ] ->
            Programs

        [ "roots" ] ->
            Roots

        [ "crater" ] ->
            Crater

        [ "gold" ] ->
            Gold

        [ "advisories" ] ->
            AdvisoriesPage

        [ "builder" ] ->
            BuilderRoute (parseBuilderPkgs raw)

        [ "advisories", _ ] ->
            AdvisoriesPage

        [ "toolchains" ] ->
            Toolchains

        [ "log" ] ->
            TransparencyLog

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


-- DEEP LINKS: query params on /#/seeds/<name> (tab, from, to)


extractQuery : Url.Url -> String
extractQuery url =
    let
        fragQuery =
            case url.fragment of
                Just frag ->
                    case String.split "?" frag of
                        _ :: rest ->
                            String.join "?" rest

                        _ ->
                            ""

                Nothing ->
                    ""
    in
    if String.isEmpty fragQuery then
        Maybe.withDefault "" url.query

    else
        fragQuery


currentTab : Url.Url -> DetailTab
currentTab url =
    case parseRoute url of
        SeedDetail _ ->
            let
                pairs =
                    parseQueryPairs (extractQuery url)
            in
            case paramValue pairs "tab" of
                "proofs" ->
                    TabCertificate

                "benchmarks" ->
                    TabBenchmarks

                "deps" ->
                    TabDeps

                "versions" ->
                    TabVersions

                "readme" ->
                    TabReadme

                _ ->
                    let
                        fromV =
                            paramValue pairs "from"

                        toV =
                            paramValue pairs "to"
                    in
                    if not (String.isEmpty fromV) && not (String.isEmpty toV) then
                        TabVersions

                    else
                        TabReadme

        _ ->
            TabReadme


parseQueryPairs : String -> List ( String, String )
parseQueryPairs query =
    query
        |> String.split "&"
        |> List.filterMap (\part ->
                case String.split "=" part of
                    k :: v :: _ ->
                        if not (String.isEmpty k) then
                            Just ( String.trim k, String.trim v )

                        else
                            Nothing

                    _ ->
                        Nothing
           )


paramValue : List ( String, String ) -> String -> String
paramValue pairs k =
    pairs
        |> List.filter (\( pk, _ ) -> pk == k)
        |> List.head
        |> Maybe.map Tuple.second
        |> Maybe.withDefault ""


paramValueOf : Url.Url -> String -> String
paramValueOf url k =
    paramValue (parseQueryPairs (extractQuery url)) k


parseBuilderPkgs : String -> List String
parseBuilderPkgs raw =
    case String.split "?" raw of
        _ :: rest ->
            rest
                |> String.join "?"
                |> String.split "&"
                |> List.filterMap (\part ->
                        case String.split "=" part of
                            k :: v :: _ ->
                                if String.startsWith "pkgs" k then
                                    Just v

                                else
                                    Nothing

                            _ ->
                                Nothing
                   )
                |> String.concat
                |> Url.percentDecode
                |> Maybe.withDefault ""
                |> String.split ","
                |> List.map String.trim
                |> List.filter (\n -> not (String.isEmpty n))
                |> uniqueKeepOrder

        _ ->
            []


uniqueKeepOrder : List String -> List String
uniqueKeepOrder xs =
    let
        step : String -> ( List String, List String ) -> ( List String, List String )
        step x ( seen, acc ) =
            if List.member x seen then
                ( seen, acc )

            else
                ( x :: seen, x :: acc )
    in
    xs
        |> List.foldl step ( [], [] )
        |> Tuple.second
        |> List.reverse


loadDetail : Route -> Cmd Msg
loadDetail route =
    case route of
        SeedDetail name ->
            Cmd.batch
                [ Api.fetchSeedDetail name GotSeedDetail
                , Api.fetchSeedInterface name GotSeedInterface
                , Api.fetchSeedBenchmarks name GotSeedBenchmarks
                , Api.fetchSeedScore name GotSeedScore
                , Api.fetchSeedAdvisories name GotSeedAdvisories
                ]

        TransparencyLog ->
            Api.fetchTransparencyLog GotTransparencyLog

        Benchmarks ->
            Api.fetchBenchmarkLeaderboard GotLeaderboard

        Crater ->
            Api.fetchCrater GotCrater

        Gold ->
            Api.fetchGold GotGold

        BuilderRoute _ ->
            Api.fetchSeeds "" False Nothing Nothing ByDownloads GotAllPackages

        Toolchains ->
            Api.fetchRebuilds GotRebuilds

        AdvisoriesPage ->
            Api.fetchAdvisories GotAdvisories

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
    , seedScore = Nothing
    , detailTab = TabReadme
    , showClaimPanel = False
    , leaderboard = Nothing
    , benchQuery = ""
    , benchH2hOnly = False
    , toolchains = []
    , rebuilds = Nothing
    , transparencyLog = Nothing
    , crater = Nothing
    , gold = Nothing
    , advisories = NotAsked
    , seedAdvisories = []
    , craterFilter = "All"
    , craterSearch = ""
    , goldDomainFilter = "All"
    , builderQuery = ""
    , builderSelected = builderSelectedFor route
    , builderResults = []
    , builderResultsLoaded = False
    , builderMissing = []
    , builderTab = "maraca"
    , builderCopiedShare = False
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
    , diffFrom = ""
    , diffTo = ""
    , versionDiff = DiffIdle
    }


placeholderHealth : Health
placeholderHealth =
    Health "ok" 0 0 0 0 0 0 0 0


httpErrorToString : Http.Error -> String
httpErrorToString err =
    case err of
        Http.BadUrl url ->
            "Bad URL: " ++ url

        Http.Timeout ->
            "Request timed out."

        Http.NetworkError ->
            "Network error. Please try again."

        Http.BadStatus status ->
            "Request failed (HTTP " ++ String.fromInt status ++ ")."

        Http.BadBody body ->
            "Invalid response: " ++ body


detailFor : Route -> SeedStatus
detailFor route =
    case route of
        SeedDetail _ ->
            DetailLoading

        _ ->
            NotRequested


builderSelectedFor : Route -> List String
builderSelectedFor route =
    case route of
        BuilderRoute pkgs ->
            uniqueKeepOrder pkgs

        _ ->
            []


fetchBuilderFor : Route -> String -> Cmd Msg
fetchBuilderFor route q =
    case route of
        BuilderRoute _ ->
            let
                qLower =
                    String.toLower (String.trim q)
            in
            if String.isEmpty qLower then
                Api.fetchSeeds "" False Nothing Nothing ByDownloads GotAllPackages

            else
                Api.fetchSeeds qLower True Nothing Nothing ByDownloads GotAllPackages

        _ ->
            Cmd.none


readyUpdate : Nav.Key -> Msg -> Data -> ( Model, Cmd Msg )
readyUpdate key msg data =
    case msg of
        NoOp ->
            ( Ready key data, Cmd.none )

        UrlChanged url ->
            let
                route =
                    parseRoute url

                nextSort =
                    if route == Rankings then
                        ByScore

                    else
                        data.sort

                nextTab =
                    currentTab url

                ( nextDiffFrom, nextDiffTo ) =
                    case ( paramValueOf url "from", paramValueOf url "to" ) of
                        ( "", "" ) ->
                            ( "", "" )

                        pair ->
                            pair

                versionDiffInit =
                    case nextTab of
                        TabVersions ->
                            if String.isEmpty nextDiffFrom || String.isEmpty nextDiffTo then
                                DiffIdle

                            else
                                DiffLoading nextDiffFrom nextDiffTo

                        _ ->
                            DiffIdle

                keepBuilderQuery =
                    case ( data.route, route ) of
                        ( BuilderRoute _, BuilderRoute _ ) ->
                            data.builderQuery

                        _ ->
                            ""
            in
            ( Ready key { data | route = route, sort = nextSort, detailTab = nextTab, seedDetail = detailFor route, seedInterface = Nothing, seedBenchmarks = [], seedScore = Nothing, seedAdvisories = [], diffFrom = nextDiffFrom, diffTo = nextDiffTo, versionDiff = versionDiffInit, builderSelected = builderSelectedFor route, builderQuery = keepBuilderQuery, builderResultsLoaded = not (List.isEmpty data.allPackages), builderCopiedShare = False }
            , Cmd.batch
                [ loadDetail route
                , case route of
                    SeedsList ->
                        fetchForRoute SeedsList data.query data.verifiedOnly data.keyword nextSort

                    Rankings ->
                        fetchForRoute Rankings data.query data.verifiedOnly data.keyword ByScore

                    Programs ->
                        fetchForRoute Programs data.query data.verifiedOnly data.keyword nextSort

                    Roots ->
                        fetchForRoute Roots data.query data.verifiedOnly data.keyword nextSort

                    _ ->
                        Cmd.none
                ]
            )

        ClickedLink request ->
            case request of
                Browser.Internal url ->
                    if
                        String.startsWith "/api/" url.path
                            || String.startsWith "/docs/" url.path
                            || url.path == "/why"
                            || url.path == "/compare"
                            || url.path == "/llms.txt"
                            || url.path == "/skill.md"
                            || url.path == "/robots.txt"
                            || url.path == "/sitemap.xml"
                            || url.path == "/mcp"
                            || url.path == "/install.sh"
                            || url.path == "/discord"
                    then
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

                        Rankings ->
                            data.query

                        Programs ->
                            data.query

                        Roots ->
                            data.query

                        _ ->
                            ""

                nextSort =
                    if route == Rankings then
                        ByScore

                    else
                        data.sort
            in
            ( Ready key
                { data
                    | route = route
                    , sort = nextSort
                    , query = keepQuery
                    , keyword = Nothing
                    , detailTab = TabReadme
                    , seedDetail = detailFor route
                    , seedInterface = Nothing
                    , seedBenchmarks = []
                    , seedScore = Nothing
                    , seedAdvisories = []
                    , builderSelected = builderSelectedFor route
                    , builderQuery = ""
                    , builderResultsLoaded = not (List.isEmpty data.allPackages)
                    , builderCopiedShare = False
                }
            , Cmd.batch
                [ loadDetail route
                , Nav.pushUrl key (Views.routeToHash route)
                , case route of
                    SeedsList ->
                        fetchForRoute SeedsList keepQuery data.verifiedOnly Nothing nextSort

                    Rankings ->
                        fetchForRoute Rankings keepQuery data.verifiedOnly Nothing ByScore

                    Programs ->
                        fetchForRoute Programs keepQuery data.verifiedOnly Nothing nextSort

                    Roots ->
                        fetchForRoute Roots keepQuery data.verifiedOnly Nothing nextSort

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
            ( Ready key { data | allPackages = resp.seeds, builderResultsLoaded = True }, Cmd.none )

        GotAllPackages (Err _) ->
            ( Ready key data, Cmd.none )

        GotSeeds (Ok resp) ->
            ( Ready key { data | seeds = resp.seeds, seedsTotal = resp.total }, Cmd.none )

        GotSeeds (Err _) ->
            ( Ready key data, Cmd.none )

        GotSeedDetail (Ok detail) ->
            let
                versions =
                    List.reverse detail.versions

                ( defaultFrom, defaultTo ) =
                    case versions of
                        latest :: prev :: _ ->
                            ( prev.version, latest.version )

                        _ ->
                            ( "", "" )

                ( fromV, toV ) =
                    if not (String.isEmpty data.diffFrom) && not (String.isEmpty data.diffTo) then
                        ( data.diffFrom, data.diffTo )

                    else
                        ( defaultFrom, defaultTo )
            in
            ( Ready key
                { data
                    | seedDetail = Loaded detail
                    , showClaimPanel = False
                    , diffFrom = fromV
                    , diffTo = toV
                    , versionDiff =
                        case data.detailTab of
                            TabVersions ->
                                if fromV /= "" then
                                    DiffLoading fromV toV

                                else
                                    DiffIdle

                            _ ->
                                DiffIdle
                }
            , case data.detailTab of
                TabVersions ->
                    if fromV /= "" then
                        Api.fetchVersionDiff detail.name fromV toV GotVersionDiff

                    else
                        Cmd.none

                _ ->
                    Cmd.none
            )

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

        GotSeedScore (Ok sc) ->
            ( Ready key { data | seedScore = Just sc }, Cmd.none )

        GotSeedScore (Err _) ->
            ( Ready key { data | seedScore = Nothing }, Cmd.none )

        GotLeaderboard (Ok lb) ->
            ( Ready key { data | leaderboard = Just lb }, Cmd.none )

        GotLeaderboard (Err _) ->
            ( Ready key data, Cmd.none )

        BenchQueryChanged q ->
            ( Ready key { data | benchQuery = q }, Cmd.none )

        ToggleBenchH2hOnly ->
            ( Ready key { data | benchH2hOnly = not data.benchH2hOnly }, Cmd.none )

        GotToolchains (Ok resp) ->
            ( Ready key { data | toolchains = resp.toolchains }, Cmd.none )

        GotToolchains (Err _) ->
            ( Ready key data, Cmd.none )

        GotTransparencyLog (Ok resp) ->
            ( Ready key { data | transparencyLog = Just resp }, Cmd.none )

        GotTransparencyLog (Err _) ->
            ( Ready key data, Cmd.none )

        GotCrater (Ok crater) ->
            ( Ready key { data | crater = Just crater }, Cmd.none )

        GotCrater (Err _) ->
            ( Ready key data, Cmd.none )

        GotGold (Ok gold) ->
            ( Ready key { data | gold = Just gold }, Cmd.none )

        GotGold (Err _) ->
            ( Ready key data, Cmd.none )

        GotAdvisories (Ok advs) ->
            ( Ready key { data | advisories = Success advs }, Cmd.none )

        GotAdvisories (Err err) ->
            ( Ready key { data | advisories = Failure err }, Cmd.none )

        GotSeedAdvisories (Ok advs) ->
            ( Ready key { data | seedAdvisories = List.filter (\a -> a.status == AdvisoryActive) advs }, Cmd.none )

        GotSeedAdvisories (Err _) ->
            ( Ready key { data | seedAdvisories = [] }, Cmd.none )

        GotRebuilds (Ok rebuilds) ->
            ( Ready key { data | rebuilds = Just rebuilds }, Cmd.none )

        GotRebuilds (Err _) ->
            ( Ready key data, Cmd.none )

        CraterFilterChanged filter ->
            ( Ready key { data | craterFilter = filter }, Cmd.none )

        CraterSearchChanged search ->
            ( Ready key { data | craterSearch = search }, Cmd.none )

        GoldDomainFilterChanged domain ->
            ( Ready key { data | goldDomainFilter = domain }, Cmd.none )

        BuilderQueryChanged q ->
            ( Ready key { data | builderQuery = q }, Cmd.none )

        BuilderTogglePkg name ->
            let
                nextSelected =
                    if List.member name data.builderSelected then
                        List.filter (\n -> n /= name) data.builderSelected

                    else
                        data.builderSelected ++ [ name ]
            in
            ( Ready key
                { data
                    | builderSelected = nextSelected
                    , builderCopiedShare = False
                }
            , Nav.replaceUrl key (Views.builderShareHash nextSelected)
            )

        BuilderApplyPreset pkgs ->
            let
                merged =
                    uniqueKeepOrder (data.builderSelected ++ pkgs)
            in
            ( Ready key
                { data
                    | builderSelected = merged
                    , builderCopiedShare = False
                }
            , Nav.replaceUrl key (Views.builderShareHash merged)
            )

        BuilderSelectTab tab ->
            ( Ready key { data | builderTab = tab }, Cmd.none )

        BuilderClearSelection ->
            ( Ready key
                { data
                    | builderSelected = []
                    , builderCopiedShare = False
                }
            , Nav.replaceUrl key (Views.builderShareHash [])
            )

        BuilderCopyShareUrl ->
            let
                shareUrl =
                    "https://maraca.dev/#" ++ Views.builderShareHash data.builderSelected
            in
            ( Ready key { data | builderCopiedShare = True }, copyToClipboard shareUrl )

        QueryChanged q ->
            let
                targetRoute =
                    case data.route of
                        Roots ->
                            Roots

                        Programs ->
                            Programs

                        Rankings ->
                            Rankings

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
            let
                shouldAutoFetch =
                    case ( tab, data.seedDetail ) of
                        ( TabVersions, Loaded detail ) ->
                            List.length detail.versions >= 2
                                && data.versionDiff == DiffIdle
                                && data.diffFrom /= ""
                                && data.diffTo /= ""

                        _ ->
                            False

                ( nextDiffState, autoDiffCmd ) =
                    case ( shouldAutoFetch, data.seedDetail ) of
                        ( True, Loaded detail ) ->
                            ( DiffLoading data.diffFrom data.diffTo
                            , Api.fetchVersionDiff detail.name data.diffFrom data.diffTo GotVersionDiff
                            )

                        _ ->
                            ( data.versionDiff, Cmd.none )
            in
            ( Ready key { data | detailTab = tab, versionDiff = nextDiffState }, autoDiffCmd )

        ToggleClaimPanel ->
            ( Ready key { data | showClaimPanel = not data.showClaimPanel }, Cmd.none )

        DiffFromChanged v ->
            ( Ready key { data | diffFrom = v }, Cmd.none )

        DiffToChanged v ->
            ( Ready key { data | diffTo = v }, Cmd.none )

        RunVersionDiff seedName fromV toV ->
            ( Ready key
                { data
                    | detailTab = TabVersions
                    , diffFrom = fromV
                    , diffTo = toV
                    , versionDiff = DiffLoading fromV toV
                }
            , Api.fetchVersionDiff seedName fromV toV GotVersionDiff
            )

        GotVersionDiff (Ok diffDoc) ->
            ( Ready key { data | versionDiff = DiffLoaded diffDoc }, Cmd.none )

        GotVersionDiff (Err err) ->
            ( Ready key { data | versionDiff = DiffFailed (httpErrorToString err) }, Cmd.none )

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
