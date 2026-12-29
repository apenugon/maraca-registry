module Api exposing
    ( createApiToken
    , deleteSeed
    , fetchBenchmarkLeaderboard
    , fetchCrater
    , fetchGold
    , fetchHealth
    , fetchMe
    , fetchRebuilds
    , fetchAdvisories
    , fetchSeedAdvisories
    , fetchSeedBenchmarks
    , fetchSeedDetail
    , fetchSeedInterface
    , fetchSeedScore
    , fetchSeeds
    , fetchTokens
    , fetchToolchains
    , fetchTransparencyLog
    , fetchVersionDiff
    , loginUser
    , logoutUser
    , registerUser
    , revokeApiToken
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

                ByScore ->
                    "score"

                BySpeed ->
                    "speed"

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
        , expect = Http.expectJson toMsg (seedDetailDecoder)
        }


fetchVersionDiff : String -> String -> String -> (Result Http.Error VersionDiffDoc -> msg) -> Cmd msg
fetchVersionDiff name fromVersion toVersion toMsg =
    Http.get
        { url =
            apiUrl
                [ "seeds", name, "diff" ]
                [ UB.string "from" fromVersion
                , UB.string "to" toVersion
                ]
        , expect = Http.expectJson toMsg versionDiffDocDecoder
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


fetchSeedScore : String -> (Result Http.Error SeedScoreData -> msg) -> Cmd msg
fetchSeedScore name toMsg =
    Http.get
        { url = apiUrl [ "seeds", name, "score" ] []
        , expect = Http.expectJson toMsg seedScoreDecoder
        }


fetchBenchmarkLeaderboard : (Result Http.Error BenchmarkLeaderboard -> msg) -> Cmd msg
fetchBenchmarkLeaderboard toMsg =
    Http.get
        { url = apiUrl [ "benchmarks", "leaderboard" ] []
        , expect = Http.expectJson toMsg benchmarkLeaderboardDecoder
        }


fetchToolchains : (Result Http.Error ToolchainResponse -> msg) -> Cmd msg
fetchToolchains toMsg =
    Http.get
        { url = apiUrl [ "toolchains" ] []
        , expect = Http.expectJson toMsg toolchainResponseDecoder
        }


fetchTransparencyLog : (Result Http.Error LogEntriesResponse -> msg) -> Cmd msg
fetchTransparencyLog toMsg =
    Http.get
        { url = apiUrl [ "log", "entries" ] [ UB.string "limit" "50" ]
        , expect = Http.expectJson toMsg logEntriesResponseDecoder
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


fetchCrater : (Result Http.Error CraterData -> msg) -> Cmd msg
fetchCrater toMsg =
    Http.get
        { url = apiUrl [ "crater" ] []
        , expect = Http.expectJson toMsg craterDataDecoder
        }


fetchGold : (Result Http.Error GoldData -> msg) -> Cmd msg
fetchGold toMsg =
    Http.get
        { url = apiUrl [ "gold" ] []
        , expect = Http.expectJson toMsg goldDataDecoder
        }


fetchRebuilds : (Result Http.Error RebuildsResponse -> msg) -> Cmd msg
fetchRebuilds toMsg =
    Http.get
        { url = apiUrl [ "toolchains", "rebuilds" ] []
        , expect = Http.expectJson toMsg rebuildsResponseDecoder
        }


fetchAdvisories : (Result Http.Error (List SecurityAdvisory) -> msg) -> Cmd msg
fetchAdvisories toMsg =
    Http.get
        { url = apiUrl [ "advisories" ] []
        , expect = Http.expectJson toMsg advisoriesResponseDecoder
        }


fetchSeedAdvisories : String -> (Result Http.Error (List SecurityAdvisory) -> msg) -> Cmd msg
fetchSeedAdvisories name toMsg =
    Http.get
        { url = apiUrl [ "seeds", name, "advisories" ] []
        , expect = Http.expectJson toMsg advisoriesResponseDecoder
        }
