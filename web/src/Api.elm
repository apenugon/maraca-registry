module Api exposing (fetchHealth, fetchSeedDetail, fetchSeeds, fetchToolchains)

import Http
import Types exposing (..)
import Url.Builder as UB


apiUrl : List String -> List UB.QueryParameter -> String
apiUrl path query =
    UB.absolute ("api" :: "v1" :: path) query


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


fetchToolchains : (Result Http.Error ToolchainResponse -> msg) -> Cmd msg
fetchToolchains toMsg =
    Http.get
        { url = apiUrl [ "toolchains" ] []
        , expect = Http.expectJson toMsg toolchainResponseDecoder
        }
