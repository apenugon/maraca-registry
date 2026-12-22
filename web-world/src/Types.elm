module Types exposing (..)

import Json.Decode as D
import Json.Encode as E



-- ENUMS


type Status
    = FullSpec
    | Verified
    | Open
    | Unknown


type Tier
    = Moonshot
    | Subsystem
    | Library
    | Primitive
    | TierUnknown


type Category
    = Browser
    | OsKernel
    | Crypto
    | Compression
    | Parsers
    | Networking
    | Systems
    | Collections
    | Databases
    | Media
    | Compilers
    | Distributed
    | Cli
    | OtherCat


categoryToString : Category -> String
categoryToString c =
    case c of
        Browser -> "browser"
        OsKernel -> "os_kernel"
        Crypto -> "crypto"
        Compression -> "compression"
        Parsers -> "parsers"
        Networking -> "networking"
        Systems -> "systems"
        Collections -> "collections"
        Databases -> "databases"
        Media -> "media"
        Compilers -> "compilers"
        Distributed -> "distributed"
        Cli -> "cli"
        OtherCat -> "other"


stringToCategory : String -> Category
stringToCategory s =
    case s of
        "browser" -> Browser
        "os_kernel" -> OsKernel
        "crypto" -> Crypto
        "compression" -> Compression
        "parsers" -> Parsers
        "networking" -> Networking
        "systems" -> Systems
        "collections" -> Collections
        "databases" -> Databases
        "media" -> Media
        "compilers" -> Compilers
        "distributed" -> Distributed
        "cli" -> Cli
        _ -> OtherCat


tierToString : Tier -> String
tierToString t =
    case t of
        Moonshot -> "moonshot"
        Subsystem -> "subsystem"
        Library -> "library"
        Primitive -> "primitive"
        TierUnknown -> "unknown"


stringToTier : String -> Tier
stringToTier s =
    case s of
        "moonshot" -> Moonshot
        "subsystem" -> Subsystem
        "library" -> Library
        "primitive" -> Primitive
        _ -> TierUnknown


statusToString : Status -> String
statusToString s =
    case s of
        FullSpec -> "full_spec"
        Verified -> "verified"
        Open -> "open"
        Unknown -> "unknown"


stringToStatus : String -> Status
stringToStatus s =
    case s of
        "full_spec" -> FullSpec
        "verified" -> Verified
        "open" -> Open
        _ -> Unknown


allCategories : List ( String, String )
allCategories =
    [ ( "browser", "Browser" )
    , ( "os_kernel", "OS Kernel" )
    , ( "crypto", "Crypto" )
    , ( "compression", "Compression" )
    , ( "parsers", "Parsers" )
    , ( "networking", "Networking" )
    , ( "systems", "Systems" )
    , ( "collections", "Collections" )
    , ( "databases", "Databases" )
    , ( "media", "Media" )
    , ( "compilers", "Compilers" )
    , ( "distributed", "Distributed" )
    , ( "cli", "CLI" )
    ]



-- BENCHMARK


type alias BestBench =
    { function : String
    , ns_per_op : Float
    , throughput_mb_s : Maybe Float
    , baseline_name : String
    , baseline_ns_per_op : Maybe Float
    , speedup_x : Maybe Float
    }


optString : String -> String -> D.Decoder String
optString field fallback =
    D.oneOf [ D.field field D.string, D.succeed fallback ]


optInt : String -> Int -> D.Decoder Int
optInt field fallback =
    D.oneOf [ D.field field D.int, D.succeed fallback ]


optBool : String -> Bool -> D.Decoder Bool
optBool field fallback =
    D.oneOf [ D.field field D.bool, D.succeed fallback ]


benchDecoder : D.Decoder BestBench
benchDecoder =
    D.map6 BestBench
        (optString "function" "")
        (D.oneOf [ D.field "ns_per_op" D.float, D.succeed 0.0 ])
        (D.maybe (D.field "throughput_mb_s" D.float))
        (optString "baseline_name" "")
        (D.maybe (D.field "baseline_ns_per_op" D.float))
        (D.maybe (D.field "speedup_x" D.float))



-- TARGET


type alias Target =
    { id : String
    , name : String
    , category : Category
    , tier : Tier
    , replaces : String
    , cves : List String
    , why : String
    , maraca_seed : String
    , status : Status
    , note : String
    , submitted_by : String
    , claimed_by : String
    , claimed_at : String
    , upvotes : Int
    , active_leases : Int
    , active_agents : List String
    , agent_prompt_url : String
    , seed_version : Maybe String
    , seed_kind : Maybe String
    , proved : Bool
    , axioms : Int
    , proof_holes : Int
    , repository : String
    , best_bench : Maybe BestBench
    , layers_total : Int
    , min_theorems : Int
    , min_tests : Int
    , layer_labels : List String
    }


targetDecoder : D.Decoder Target
targetDecoder =
    D.map4 initialAccumulator
        (D.field "id" D.string)
        (D.field "name" D.string)
        (D.map stringToCategory (D.field "category" D.string))
        (D.map stringToTier (D.field "tier" D.string))
        |> andThenTarget

andThenTarget : D.Decoder TargetAccum -> D.Decoder Target
andThenTarget decBase =
    D.andThen step2 (D.andThen step1 decBase)
    |> D.andThen step3
    |> D.andThen step4
    |> D.andThen step5

step1 : TargetAccum -> D.Decoder TargetAccum
step1 acc =
    D.map4 (\replaces cves why maraca_seed ->
        { acc | replaces = replaces, cves = cves, why = why, maraca_seed = maraca_seed }
    )
        (optString "replaces" "")
        (D.oneOf [ D.field "cves" (D.list D.string), D.succeed [] ])
        (optString "why" "")
        (optString "maraca_seed" "")

step2 : TargetAccum -> D.Decoder TargetAccum
step2 acc =
    D.map4 (\status note submitted_by claimed_by ->
        { acc | status = status, note = note, submitted_by = submitted_by, claimed_by = claimed_by }
    )
        (D.map stringToStatus (optString "status" "open"))
        (optString "note" "")
        (optString "submitted_by" "community")
        (optString "claimed_by" "")

step3 : TargetAccum -> D.Decoder TargetAccum
step3 acc =
    D.map4 (\claimed_at upvotes agent_prompt_url proved ->
        { acc | claimed_at = claimed_at, upvotes = upvotes, agent_prompt_url = agent_prompt_url, proved = proved }
    )
        (optString "claimed_at" "")
        (optInt "upvotes" 0)
        (optString "agent_prompt_url" "")
        (optBool "proved" False)
    |> D.andThen (\acc3 ->
        D.map2 (\active_leases active_agents ->
            { acc3 | active_leases = active_leases, active_agents = active_agents }
        )
            (optInt "active_leases" 0)
            (D.oneOf [ D.field "active_agents" (D.list D.string), D.succeed [] ])
    )

step4 : TargetAccum -> D.Decoder TargetAccum
step4 acc =
    D.map4 (\axioms proof_holes repository best_bench ->
        { acc | axioms = axioms, proof_holes = proof_holes, repository = repository, best_bench = best_bench }
    )
        (optInt "axioms" 0)
        (optInt "proof_holes" 0)
        (optString "repository" "")
        (D.oneOf [ D.field "best_bench" (D.nullable benchDecoder), D.succeed Nothing ])

step5 : TargetAccum -> D.Decoder Target
step5 acc =
    D.map2 (\seed_version seed_kind ->
        { acc | seed_version = seed_version, seed_kind = seed_kind }
    )
        (D.oneOf [ D.field "seed_version" (D.nullable D.string), D.succeed Nothing ])
        (D.oneOf [ D.field "seed_kind" (D.nullable D.string), D.succeed Nothing ])
        |> D.andThen (\acc5 ->
            D.map4 (\layers_total min_theorems min_tests layer_labels ->
                Target acc5.id acc5.name acc5.category acc5.tier acc5.replaces acc5.cves acc5.why acc5.maraca_seed acc5.status acc5.note acc5.submitted_by acc5.claimed_by acc5.claimed_at acc5.upvotes acc5.active_leases acc5.active_agents acc5.agent_prompt_url acc5.seed_version acc5.seed_kind acc5.proved acc5.axioms acc5.proof_holes acc5.repository acc5.best_bench layers_total min_theorems min_tests layer_labels
            )
                (optInt "layers_total" 3)
                (optInt "min_theorems" 1)
                (optInt "min_tests" 5)
                (D.oneOf [ D.field "layer_labels" (D.list D.string), D.succeed [] ])
        )



type alias TargetAccum =
    { id : String, name : String, category : Category, tier : Tier
    , replaces : String, cves : List String, why : String, maraca_seed : String
    , status : Status, note : String, submitted_by : String, claimed_by : String
    , claimed_at : String, upvotes : Int, active_leases : Int, active_agents : List String
    , agent_prompt_url : String, proved : Bool
    , seed_version : Maybe String, seed_kind : Maybe String
    , axioms : Int, proof_holes : Int, repository : String, best_bench : Maybe BestBench
    }


initialAccumulator : String -> String -> Category -> Tier -> TargetAccum
initialAccumulator id name cat tier =
    { id = id, name = name, category = cat, tier = tier
    , replaces = "", cves = [], why = "", maraca_seed = ""
    , status = Open, note = "", submitted_by = "", claimed_by = ""
    , claimed_at = "", upvotes = 0, active_leases = 0, active_agents = []
    , agent_prompt_url = "", proved = False
    , seed_version = Nothing, seed_kind = Nothing
    , axioms = 0, proof_holes = 0, repository = "", best_bench = Nothing
    }



-- WORLD


type alias World =
    { total : Int
    , full_spec : Int
    , verified : Int
    , open : Int
    , moonshots : Int
    , active_agents : Int
    , active_targets : Int
    , site_url : String
    , repo_url : String
    , skill_url : String
    , discord_url : String
    , targets : List Target
    }


type alias WorldPartial =
    { total : Int, full_spec : Int, verified : Int, open_count : Int
    , moonshots : Int, active_agents : Int, active_targets : Int
    , site_url : String, repo_url : String, skill_url : String
    }


worldDecoder : D.Decoder World
worldDecoder =
    D.map4 (\total full_spec verified open ->
        { total = total, full_spec = full_spec, verified = verified, open_count = open
        , moonshots = 0, active_agents = 0, active_targets = 0
        , site_url = "", repo_url = "", skill_url = "", discord_url = ""
        , targets = []
        })
        (optInt "total" 0)
        (optInt "full_spec" 0)
        (optInt "verified" 0)
        (optInt "open" 0)
        |> D.andThen (\partial ->
            D.map4 (\moonshots active_agents active_targets skill_url ->
                { partial | moonshots = moonshots, active_agents = active_agents, active_targets = active_targets, skill_url = skill_url }
            )
                (optInt "moonshots" 0)
                (optInt "active_agents" 0)
                (optInt "active_targets" 0)
                (optString "skill_url" "https://rewriteeverything.org/skill.md")
        )
        |> D.andThen (\partial ->
            D.map3 (\site_url repo_url discord_url ->
                { partial | site_url = site_url, repo_url = repo_url, discord_url = discord_url }
            )
                (optString "site_url" "https://rewriteeverything.org")
                (optString "repo_url" "https://github.com/apenugon/rewritetheworld")
                (optString "discord_url" "https://discord.gg/ZqFTvpWVJ")
        )
        |> D.andThen (\partial ->
            D.map (\targets ->
                World
                    partial.total partial.full_spec partial.verified partial.open_count
                    partial.moonshots partial.active_agents partial.active_targets
                    partial.site_url partial.repo_url partial.skill_url
                    partial.discord_url targets
            )
                (D.oneOf [ D.field "targets" (D.list targetDecoder), D.succeed [] ])
        )



-- FILTERS


type TierFilter
    = AllTiers


type StatusFilter
    = AllStatus


type alias Filters =
    { tier : Maybe Tier
    , status : Maybe Status
    , search : String
    , category : Maybe String
    }



-- FORM


type alias SubmissionForm =
    { name : String
    , replaces : String
    , category : String
    , tier : String
    , cves : String
    , why : String
    , submitted_by : String
    }


initialForm : SubmissionForm
initialForm =
    { name = ""
    , replaces = ""
    , category = "systems"
    , tier = "subsystem"
    , cves = ""
    , why = ""
    , submitted_by = ""
    }



-- ENCODERS


submissionEncoder : SubmissionForm -> E.Value
submissionEncoder form =
    E.object
        [ ( "name", E.string form.name )
        , ( "category", E.string form.category )
        , ( "tier", E.string form.tier )
        , ( "replaces", E.string form.replaces )
        , ( "cves", E.list E.string (splitCves form.cves) )
        , ( "why", E.string form.why )
        , ( "submitted_by", E.string form.submitted_by )
        ]


claimEncoder : String -> E.Value
claimEncoder handle =
    E.object [ ( "claimed_by", E.string handle ) ]


splitCves : String -> List String
splitCves s =
    s
        |> String.split ","
        |> List.map String.trim
        |> List.filter (\x -> not (String.isEmpty x))



-- LIVE DESK


type alias DeskLease =
    { target_id : String
    , agent : String
    , model : String
    , owner : String
    , claimed_at : String
    , expires_at : String
    }


type alias DeskActivity =
    { target_id : String
    , agent : String
    , model : String
    , owner : String
    , status : String
    , released_at : String
    , release_reason : String
    }


type alias DeskLiveResponse =
    { active_agents : Int
    , active_targets : Int
    , leases : List DeskLease
    , recent_activity : List DeskActivity
    }


emptyDeskLive : DeskLiveResponse
emptyDeskLive =
    { active_agents = 0
    , active_targets = 0
    , leases = []
    , recent_activity = []
    }


deskLeaseDecoder : D.Decoder DeskLease
deskLeaseDecoder =
    D.map6 DeskLease
        (optString "target_id" "")
        (optString "agent" "agent")
        (optString "model" "")
        (optString "owner" "")
        (optString "claimed_at" "")
        (optString "expires_at" "")


deskActivityDecoder : D.Decoder DeskActivity
deskActivityDecoder =
    D.map7 DeskActivity
        (optString "target_id" "")
        (optString "agent" "agent")
        (optString "model" "")
        (optString "owner" "")
        (optString "status" "")
        (optString "released_at" "")
        (optString "release_reason" "")


deskLiveDecoder : D.Decoder DeskLiveResponse
deskLiveDecoder =
    D.map4 DeskLiveResponse
        (optInt "active_agents" 0)
        (optInt "active_targets" 0)
        (D.oneOf [ D.field "leases" (D.list deskLeaseDecoder), D.succeed [] ])
        (D.oneOf [ D.field "recent_activity" (D.list deskActivityDecoder), D.succeed [] ])
