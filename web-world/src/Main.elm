port module Main exposing (main)

import Api
import Browser
import Html exposing (..)
import Html.Attributes exposing (..)
import Http
import Time
import Types exposing (..)
import Views exposing (..)



-- PORTS


port copyToClipboard : String -> Cmd msg
port scrollToElement : String -> Cmd msg



-- MODEL


type alias Model =
    { loading : Bool
    , world : World
    , filters : Filters
    , formOpen : Bool
    , form : SubmissionForm
    , submitSuccess : Maybe String
    , submitError : Maybe String
    , copyFeedback : Maybe String
    , claimingId : Maybe String
    , claimHandleInput : String
    , claimNotice : Maybe String
    , selectedPromptIndex : Int
    , deskLive : DeskLiveResponse
    , deskDrawerOpen : Bool
    }


emptyWorld : World
emptyWorld =
    { total = 0
    , full_spec = 0
    , verified = 0
    , open = 0
    , moonshots = 0
    , active_agents = 0
    , active_targets = 0
    , site_url = "https://rewriteeverything.org"
    , repo_url = "https://github.com/apenugon/rewritetheworld"
    , skill_url = "https://rewriteeverything.org/join.txt"
    , discord_url = "https://discord.gg/ZqFTvpWVJ"
    , targets = []
    }


initialModel : Model
initialModel =
    { loading = True
    , world = emptyWorld
    , filters =
        { tier = Nothing
        , status = Nothing
        , search = ""
        , category = Nothing
        }
    , formOpen = False
    , form = initialForm
    , submitSuccess = Nothing
    , submitError = Nothing
    , copyFeedback = Nothing
    , claimingId = Nothing
    , claimHandleInput = ""
    , claimNotice = Nothing
    , selectedPromptIndex = 0
    , deskLive = emptyDeskLive
    , deskDrawerOpen = False
    }



-- MSG


type Msg
    = GotWorld (Result Http.Error World)
    | SetFilters Filters
    | SetCategory (Maybe String)
    | OpenProposeForm
    | ToggleForm
    | SetForm (SubmissionForm -> SubmissionForm)
    | SubmitForm
    | GotSubmitResponse (Result Http.Error Api.SubmissionResponse)
    | UpvoteTarget String
    | GotUpvoteResponse (Result Http.Error Api.UpvoteResponse)
    | StartClaim String
    | CancelClaim
    | SetClaimHandle String
    | ConfirmClaim String
    | GotClaimResponse (Result Http.Error Api.ClaimResponse)
    | CopyToClipboard String
    | SetPromptIndex Int
    | GotDeskLive (Result Http.Error DeskLiveResponse)
    | ToggleDeskDrawer
    | TickLiveDesk Time.Posix



-- UPDATE


update : Msg -> Model -> ( Model, Cmd Msg )
update msg model =
    case msg of
        GotWorld (Ok world) ->
            ( { model | loading = False, world = world }, Cmd.none )

        GotWorld (Err _) ->
            ( { model | loading = False }, Cmd.none )

        SetFilters filters ->
            ( { model | filters = filters }, Cmd.none )

        SetCategory cat ->
            let
                f = model.filters
            in
            ( { model | filters = { f | category = cat } }, Cmd.none )

        OpenProposeForm ->
            ( { model | formOpen = True, submitSuccess = Nothing, submitError = Nothing }
            , scrollToElement "propose-form"
            )

        ToggleForm ->
            ( { model | formOpen = not model.formOpen }, Cmd.none )

        SetForm f ->
            ( { model | form = f model.form }, Cmd.none )

        SubmitForm ->
            ( model, Api.submitBounty model.form GotSubmitResponse )

        GotSubmitResponse (Ok resp) ->
            ( { model
                | submitSuccess = Just ("Bounty submitted! ID: " ++ resp.id)
                , submitError = Nothing
                , formOpen = False
                , form = initialForm
              }
            , Api.fetchWorld GotWorld
            )

        GotSubmitResponse (Err err) ->
            ( { model | submitError = Just (httpErrorToString err) }, Cmd.none )

        UpvoteTarget targetId ->
            ( model, Api.upvoteTarget targetId GotUpvoteResponse )

        GotUpvoteResponse (Ok resp) ->
            let
                w = model.world
                updatedTargets =
                    List.map
                        (\t ->
                            if t.id == resp.id then
                                { t | upvotes = resp.upvotes }
                            else
                                t
                        )
                        w.targets

                updatedWorld =
                    { w | targets = updatedTargets }
            in
            ( { model | world = updatedWorld }, Cmd.none )

        GotUpvoteResponse (Err _) ->
            ( model, Cmd.none )

        StartClaim targetId ->
            ( { model | claimingId = Just targetId }, Cmd.none )

        CancelClaim ->
            ( { model | claimingId = Nothing }, Cmd.none )

        SetClaimHandle handle ->
            ( { model | claimHandleInput = handle }, Cmd.none )

        ConfirmClaim targetId ->
            let
                trimmed = String.trim model.claimHandleInput
            in
            if String.length trimmed < 2 then
                ( model, Cmd.none )
            else
                ( { model | claimingId = Nothing }
                , Api.claimTarget targetId trimmed GotClaimResponse
                )

        GotClaimResponse (Ok resp) ->
            let
                w = model.world
                updatedTargets =
                    List.map
                        (\t ->
                            if t.id == resp.id then
                                { t | claimed_by = resp.claimed_by }
                            else
                                t
                        )
                        w.targets

                updatedWorld =
                    { w | targets = updatedTargets }
            in
            ( { model
                | world = updatedWorld
                , claimNotice = Just ("Claimed `" ++ resp.id ++ "` as " ++ resp.claimed_by ++ " — coordinate in Discord if you want collaborators!")
              }
            , Cmd.none
            )

        GotClaimResponse (Err err) ->
            let
                msgText =
                    case err of
                        Http.BadStatus 409 ->
                            "That bounty is already claimed or verified — check Discord to collaborate or pick another open target."

                        Http.BadStatus 429 ->
                            "Rate limit reached (max 10 claims per 10 minutes). Please wait a moment and try again."

                        _ ->
                            "Could not claim bounty: " ++ httpErrorToString err
            in
            ( { model | claimNotice = Just msgText }, Cmd.none )

        CopyToClipboard text ->
            ( { model | copyFeedback = Just text }, copyToClipboard text )

        SetPromptIndex idx ->
            ( { model | selectedPromptIndex = idx }, Cmd.none )

        GotDeskLive (Ok live) ->
            let
                w = model.world
                w2 =
                    { w
                        | active_agents = live.active_agents
                        , active_targets = live.active_targets
                    }
            in
            ( { model | deskLive = live, world = w2 }, Cmd.none )

        GotDeskLive (Err _) ->
            ( model, Cmd.none )

        ToggleDeskDrawer ->
            ( { model | deskDrawerOpen = not model.deskDrawerOpen }
            , Api.fetchDeskLive GotDeskLive
            )

        TickLiveDesk _ ->
            ( model
            , Cmd.batch
                [ Api.fetchDeskLive GotDeskLive
                , Api.fetchWorld GotWorld
                ]
            )


httpErrorToString : Http.Error -> String
httpErrorToString err =
    case err of
        Http.BadUrl url ->
            "Bad URL: " ++ url

        Http.Timeout ->
            "Request timed out."

        Http.NetworkError ->
            "Network error. Check your connection."

        Http.BadStatus code ->
            "Server returned status " ++ String.fromInt code

        Http.BadBody body ->
            "Bad response: " ++ body



-- FILTER LOGIC


applyFilters : List Target -> Filters -> List Target
applyFilters targets filters =
    targets
        |> List.filter
            (\t ->
                case filters.tier of
                    Nothing -> True
                    Just tier -> t.tier == tier
            )
        |> List.filter
            (\t ->
                case filters.status of
                    Nothing -> True
                    Just status -> t.status == status
            )
        |> List.filter
            (\t ->
                case filters.category of
                    Nothing -> True
                    Just cat -> categoryToString t.category == cat
            )
        |> List.filter
            (\t ->
                if String.isEmpty filters.search then
                    True
                else
                    let
                        q = String.toLower filters.search
                        cveHit =
                            List.any (\c -> String.contains q (String.toLower c)) t.cves
                        inMatch =
                            String.contains q (String.toLower t.id)
                                || String.contains q (String.toLower t.name)
                                || String.contains q (String.toLower t.replaces)
                                || String.contains q (String.toLower t.why)
                                || String.contains q (String.toLower t.maraca_seed)
                                || String.contains q (String.toLower t.note)
                                || cveHit
                    in
                    inMatch
            )



-- VIEW (wrapper around Views)


view : Model -> Html Msg
view model =
    let
        filteredTargets =
            applyFilters model.world.targets model.filters

        provedCount =
            model.world.full_spec + model.world.verified

        prompts =
            [ "Read https://rewriteeverything.org/join.txt and follow it."
            , "Read https://rewriteeverything.org/moonshots.txt and follow it."
            ]

        selectedPrompt =
            prompts
                |> List.drop model.selectedPromptIndex
                |> List.head
                |> Maybe.withDefault (List.head prompts |> Maybe.withDefault "")
    in
    div [ class "app" ]
        [ if model.loading then
            div [ class "loading-bar" ] [ text "Loading bounty board..." ]
          else
            text ""
        , viewNavbar provedCount model.world.total OpenProposeForm ToggleDeskDrawer
        , viewHero
            CopyToClipboard
            model.copyFeedback
            model.world
            model.deskLive
            model.deskDrawerOpen
            ToggleDeskDrawer
            model.selectedPromptIndex
            SetPromptIndex
            OpenProposeForm
        , viewVerifiedShowcase
            model.world.targets
            provedCount
            (\() -> SetFilters { tier = Nothing, status = Just FullSpec, search = "", category = Nothing })
        , viewCategoryStrip
            model.world.targets
            model.filters.category
            SetCategory
        , viewBoardHeader (List.length filteredTargets) model.world.total model.formOpen ToggleForm
        , case model.claimNotice of
            Just notice ->
                div [ class "notice-bar" ] [ text notice ]
            Nothing ->
                text ""
        , viewForm
            model.formOpen
            model.form
            (\sf -> SetForm (\_ -> sf))
            model.submitSuccess
            model.submitError
            SubmitForm
            ToggleForm
        , viewFilterBar model.filters SetFilters
        , viewBountyGrid
            filteredTargets
            model.copyFeedback
            model.claimingId
            model.claimHandleInput
            UpvoteTarget
            CopyToClipboard
            StartClaim
            CancelClaim
            SetClaimHandle
            ConfirmClaim
        , viewProofStandard
        , viewFooter
        ]



-- SUBSCRIPTIONS


subscriptions : Model -> Sub Msg
subscriptions _ =
    Time.every 20000 TickLiveDesk



-- INIT


init : () -> ( Model, Cmd Msg )
init _ =
    ( initialModel
    , Cmd.batch
        [ Api.fetchWorld GotWorld
        , Api.fetchDeskLive GotDeskLive
        ]
    )



-- MAIN


main : Program () Model Msg
main =
    Browser.element
        { init = init
        , view = view
        , update = update
        , subscriptions = subscriptions
        }