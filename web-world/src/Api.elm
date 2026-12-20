module Api exposing (fetchWorld, fetchDeskLive, submitBounty, upvoteTarget, claimTarget, SubmissionResponse, UpvoteResponse, ClaimResponse)

import Http
import Json.Decode as D
import Json.Encode as E
import Task
import Types exposing (World, DeskLiveResponse, submissionEncoder, claimEncoder)


fetchWorld : (Result Http.Error World -> msg) -> Cmd msg
fetchWorld toMsg =
    Http.get
        { url = "/api/v1/world"
        , expect = Http.expectJson toMsg Types.worldDecoder
        }


fetchDeskLive : (Result Http.Error DeskLiveResponse -> msg) -> Cmd msg
fetchDeskLive toMsg =
    Http.get
        { url = "/api/desk/live"
        , expect = Http.expectJson toMsg Types.deskLiveDecoder
        }


submitBounty : Types.SubmissionForm -> (Result Http.Error SubmissionResponse -> msg) -> Cmd msg
submitBounty form toMsg =
    Http.post
        { url = "/api/v1/world/targets"
        , body = Http.jsonBody (submissionEncoder form)
        , expect = Http.expectJson toMsg submissionResponseDecoder
        }


type alias SubmissionResponse =
    { ok : Bool, id : String, agent_prompt_url : String }


submissionResponseDecoder : D.Decoder SubmissionResponse
submissionResponseDecoder =
    D.map3 SubmissionResponse
        (D.field "ok" D.bool)
        (D.field "id" D.string)
        (D.field "agent_prompt_url" D.string)


upvoteTarget : String -> (Result Http.Error UpvoteResponse -> msg) -> Cmd msg
upvoteTarget targetId toMsg =
    Http.post
        { url = "/api/v1/world/targets/" ++ targetId ++ "/upvote"
        , body = Http.emptyBody
        , expect = Http.expectJson toMsg upvoteResponseDecoder
        }


type alias UpvoteResponse =
    { ok : Bool, id : String, upvotes : Int }


upvoteResponseDecoder : D.Decoder UpvoteResponse
upvoteResponseDecoder =
    D.map3 UpvoteResponse
        (D.field "ok" D.bool)
        (D.field "id" D.string)
        (D.field "upvotes" D.int)


claimTarget : String -> String -> (Result Http.Error ClaimResponse -> msg) -> Cmd msg
claimTarget targetId handle toMsg =
    Http.post
        { url = "/api/v1/world/targets/" ++ targetId ++ "/claim"
        , body = Http.jsonBody (claimEncoder handle)
        , expect = Http.expectJson toMsg claimResponseDecoder
        }


type alias ClaimResponse =
    { ok : Bool, id : String, claimed_by : String }


claimResponseDecoder : D.Decoder ClaimResponse
claimResponseDecoder =
    D.map3 ClaimResponse
        (D.field "ok" D.bool)
        (D.field "id" D.string)
        (D.field "claimed_by" D.string)