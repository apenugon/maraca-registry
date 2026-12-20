module Api exposing
    ( createApiToken
    , createWorldTarget
    , deleteSeed
    , fetchHealth
    , fetchMe
    , fetchSeedBenchmarks
    , fetchSeedDetail
    , fetchSeedInterface
    , fetchSeeds
    , fetchTokens
    , fetchToolchains
    , fetchWorld
    , loginUser
    , logoutUser
    , registerUser
    , revokeApiToken
    , upvoteWorldTarget
    )

import Http
import Json.Decode as Decode
import Json.Encode as Encode
import Types exposing (..)
import Url.Builder as UB


apiUrl : List String -> List UB.QueryParameter -> String
apiUrl path query =
    UB.absolute ("api" :: "v1" :: path) query


expectJsonWithError : (Result String a -> msg) -> Decode.Decoder a -> Http.Expect msg
expectJsonWithError toMsg decoder =
    Http.expectStringResponse toMsg <|
        \response ->
            case response of
                Http.BadUrl_ url ->
                    Err ("Bad URL: " ++ url)

                Http.Timeout_ ->
                    Err "Request timed out."

                Http.NetworkError_ ->
                    Err "Network error. Please try again."

                Http.BadStatus_ meta body ->
                    case Decode.decodeString (Decode.field "error" Decode.string) body of
                        Ok msg ->
                            Err msg

                        Err _ ->
                            Err ("Request failed (HTTP " ++ String.fromInt meta.statusCode ++ ").")

                Http.GoodStatus_ _ body ->
                    case Decode.decodeString decoder body of
                        Ok val ->
                            Ok val

                        Err e ->
                            Err ("Invalid response: " ++ Decode.errorToString e)


authHeader : String -> Http.Header
authHeader token =
    Http.header "Authorization" ("Bearer " ++ token)


searchQuery : String -> Bool -> Maybe String -> Maybe String -> SortKey -> List UB.QueryParameter
searchQuery q verifiedOnly keyword kind sort =
    let
        sortStr =
            case sort of
                ByDownloads ->
                    "downloads"

                ByName ->
                    "name"

                ByUpdated ->
                    "updated"

        qParam =
            if String.isEmpty (String.trim q) then
                []

            else
                [ UB.string "q" (String.trim q) ]

        verParam =
            if verifiedOnly then
                [ UB.string "verified" "true" ]

            else
                []

        kwParam =
            case keyword of
                Just kw ->
                    [ UB.string "keyword" kw ]

                Nothing ->
                    []

        kindParam =
            case kind of
                Just k ->
                    [ UB.string "kind" k ]

                Nothing ->
                    []
    in
    qParam ++ verParam ++ kwParam ++ kindParam ++ [ UB.string "sort" sortStr ]


fetchHealth : (Result Http.Error Health -> msg) -> Cmd msg
fetchHealth toMsg =
    Http.get
        { url = apiUrl [ "health" ] []
        , expect = Http.expectJson toMsg healthDecoder
        }


fetchSeeds : String -> Bool -> Maybe String -> Maybe String -> SortKey -> (Result Http.Error SeedSearchResponse -> msg) -> Cmd msg
fetchSeeds q verifiedOnly keyword kind sort toMsg =
    Http.get
        { url = apiUrl [ "seeds" ] (searchQuery q verifiedOnly keyword kind sort)
        , expect = Http.expectJson toMsg seedSearchDecoder
        }


fetchSeedDetail : String -> (Result Http.Error SeedDetailData -> msg) -> Cmd msg
fetchSeedDetail name toMsg =
    Http.get
        { url = apiUrl [ "seeds", name ] []
        , expect = Http.expectJson toMsg seedDetailDecoder
        }


fetchSeedInterface : String -> (Result Http.Error SeedInterfaceData -> msg) -> Cmd msg
fetchSeedInterface name toMsg =
    Http.get
        { url = apiUrl [ "seeds", name, "interface" ] []
        , expect = Http.expectJson toMsg seedInterfaceDecoder
        }


fetchSeedBenchmarks : String -> (Result Http.Error BenchmarksResponse -> msg) -> Cmd msg
fetchSeedBenchmarks name toMsg =
    Http.get
        { url = apiUrl [ "seeds", name, "benchmarks" ] []
        , expect = Http.expectJson toMsg benchmarksResponseDecoder
        }


fetchToolchains : (Result Http.Error ToolchainResponse -> msg) -> Cmd msg
fetchToolchains toMsg =
    Http.get
        { url = apiUrl [ "toolchains" ] []
        , expect = Http.expectJson toMsg toolchainResponseDecoder
        }


registerUser : String -> String -> String -> (Result String AuthResponse -> msg) -> Cmd msg
registerUser username email password toMsg =
    Http.post
        { url = apiUrl [ "auth", "register" ] []
        , body =
            Http.jsonBody
                (Encode.object
                    [ ( "username", Encode.string username )
                    , ( "email", Encode.string email )
                    , ( "password", Encode.string password )
                    ]
                )
        , expect = expectJsonWithError toMsg authResponseDecoder
        }


loginUser : String -> String -> (Result String AuthResponse -> msg) -> Cmd msg
loginUser identifier password toMsg =
    Http.post
        { url = apiUrl [ "auth", "login" ] []
        , body =
            Http.jsonBody
                (Encode.object
                    [ ( "identifier", Encode.string identifier )
                    , ( "password", Encode.string password )
                    ]
                )
        , expect = expectJsonWithError toMsg authResponseDecoder
        }


logoutUser : String -> (Result Http.Error () -> msg) -> Cmd msg
logoutUser sessionToken toMsg =
    Http.request
        { method = "POST"
        , headers = [ authHeader sessionToken ]
        , url = apiUrl [ "auth", "logout" ] []
        , body = Http.emptyBody
        , expect = Http.expectWhatever toMsg
        , timeout = Nothing
        , tracker = Nothing
        }


fetchMe : String -> (Result String UserProfile -> msg) -> Cmd msg
fetchMe sessionToken toMsg =
    Http.request
        { method = "GET"
        , headers = [ authHeader sessionToken ]
        , url = apiUrl [ "me" ] []
        , body = Http.emptyBody
        , expect = expectJsonWithError toMsg userProfileDecoder
        , timeout = Nothing
        , tracker = Nothing
        }


fetchTokens : String -> (Result String (List ApiTokenInfo) -> msg) -> Cmd msg
fetchTokens sessionToken toMsg =
    Http.request
        { method = "GET"
        , headers = [ authHeader sessionToken ]
        , url = apiUrl [ "tokens" ] []
        , body = Http.emptyBody
        , expect = expectJsonWithError toMsg (Decode.field "tokens" (Decode.list apiTokenInfoDecoder))
        , timeout = Nothing
        , tracker = Nothing
        }


createApiToken : String -> String -> (Result String CreatedApiToken -> msg) -> Cmd msg
createApiToken sessionToken name toMsg =
    Http.request
        { method = "POST"
        , headers = [ authHeader sessionToken ]
        , url = apiUrl [ "tokens" ] []
        , body = Http.jsonBody (Encode.object [ ( "name", Encode.string name ) ])
        , expect = expectJsonWithError toMsg createdApiTokenDecoder
        , timeout = Nothing
        , tracker = Nothing
        }


revokeApiToken : String -> Int -> (Result String Int -> msg) -> Cmd msg
revokeApiToken sessionToken id toMsg =
    Http.request
        { method = "DELETE"
        , headers = [ authHeader sessionToken ]
        , url = apiUrl [ "tokens", String.fromInt id ] []
        , body = Http.emptyBody
        , expect = expectJsonWithError toMsg (Decode.succeed id)
        , timeout = Nothing
        , tracker = Nothing
        }


fetchWorld : (Result Http.Error WorldResponse -> msg) -> Cmd msg
fetchWorld toMsg =
    Http.get
        { url = apiUrl [ "world" ] []
        , expect = Http.expectJson toMsg worldResponseDecoder
        }


createWorldTarget :
    Maybe String
    -> { name : String, category : String, tier : String, replaces : String, cves : List String, why : String, submittedBy : String }
    -> (Result String String -> msg)
    -> Cmd msg
createWorldTarget maybeTok payload toMsg =
    let
        hdrs =
            case maybeTok of
                Just t ->
                    [ authHeader t ]

                Nothing ->
                    []
    in
    Http.request
        { method = "POST"
        , headers = hdrs
        , url = apiUrl [ "world", "targets" ] []
        , body =
            Http.jsonBody
                (Encode.object
                    [ ( "name", Encode.string payload.name )
                    , ( "category", Encode.string payload.category )
                    , ( "tier", Encode.string payload.tier )
                    , ( "replaces", Encode.string payload.replaces )
                    , ( "cves", Encode.list Encode.string payload.cves )
                    , ( "why", Encode.string payload.why )
                    , ( "submitted_by", Encode.string payload.submittedBy )
                    ]
                )
        , expect = expectJsonWithError toMsg (Decode.field "id" Decode.string)
        , timeout = Nothing
        , tracker = Nothing
        }


upvoteWorldTarget : String -> (Result Http.Error ( String, Int ) -> msg) -> Cmd msg
upvoteWorldTarget id toMsg =
    Http.post
        { url = apiUrl [ "world", "targets", id, "upvote" ] []
        , body = Http.emptyBody
        , expect =
            Http.expectJson toMsg
                (Decode.map2 Tuple.pair
                    (Decode.field "id" Decode.string)
                    (Decode.field "upvotes" Decode.int)
                )
        }


deleteSeed : String -> String -> (Result String String -> msg) -> Cmd msg
deleteSeed sessionToken name toMsg =
    Http.request
        { method = "DELETE"
        , headers = [ authHeader sessionToken ]
        , url = apiUrl [ "seeds", name ] []
        , body = Http.emptyBody
        , expect = expectJsonWithError toMsg (Decode.succeed name)
        , timeout = Nothing
        , tracker = Nothing
        }
