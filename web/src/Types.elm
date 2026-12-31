module Types exposing (..)

import Browser
import Browser.Navigation as Nav
import Dict
import Http
import Json.Decode as Json
import Url


type Route
    = Home
    | SeedsList
    | Rankings
    | Benchmarks
    | Programs
    | Roots
    | SeedDetail String
    | Toolchains
    | TransparencyLog
    | QuickStart
    | Account
    | Crater
    | Gold
    | AdvisoriesPage
    | BuilderRoute (List String)


type AdvisoryStatus
    = AdvisoryActive
    | AdvisoryWithdrawn


type AdvisorySeverity
    = SevCritical
    | SevHigh
    | SevMedium
    | SevLow
    | SevUnknown


type AuthTab
    = AuthLogin
    | AuthRegister


type DetailTab
    = TabReadme
    | TabCertificate
    | TabBenchmarks
    | TabDeps
    | TabVersions


type SortKey
    = ByDownloads
    | ByScore
    | BySpeed
    | ByName
    | ByUpdated


type SeedStatus
    = NotRequested
    | DetailLoading
    | DetailFailed Http.Error
    | Loaded SeedDetailData


type Model
    = Loading Nav.Key
    | LoadFailed Nav.Key Http.Error
    | Ready Nav.Key Data


type alias Data =
    { route : Route
    , health : Health
    , allPackages : List SeedSummary
    , seeds : List SeedSummary
    , seedsTotal : Int
    , query : String
    , verifiedOnly : Bool
    , zeroAxiomsOnly : Bool
    , keyword : Maybe String
    , sort : SortKey
    , seedDetail : SeedStatus
    , seedInterface : Maybe SeedInterfaceData
    , seedBenchmarks : List BenchmarkRun
    , seedScore : Maybe SeedScoreData
    , detailTab : DetailTab
    , showClaimPanel : Bool
    , leaderboard : Maybe BenchmarkLeaderboard
    , benchQuery : String
    , benchH2hOnly : Bool
    , toolchains : List Toolchain
    , rebuilds : Maybe RebuildsResponse
    , transparencyLog : Maybe LogEntriesResponse
    , crater : Maybe CraterData
    , gold : Maybe GoldData
    , advisories : RemoteData (List SecurityAdvisory)
    , seedAdvisories : List SecurityAdvisory
    , craterFilter : String
    , craterSearch : String
    , goldDomainFilter : String
    , builderQuery : String
    , builderSelected : List String
    , builderResults : List SeedSummary
    , builderResultsLoaded : Bool
    , builderMissing : List String
    , builderTab : String
    , builderCopiedShare : Bool
    , copiedCmd : Maybe String
    , seedRequest : Int
    , sessionToken : Maybe String
    , currentUser : Maybe UserProfile
    , authTab : AuthTab
    , authUsername : String
    , authEmail : String
    , authPassword : String
    , authBusy : Bool
    , authError : Maybe String
    , apiTokens : List ApiTokenInfo
    , newTokenName : String
    , createdToken : Maybe CreatedApiToken
    , tokenError : Maybe String
    , tokenBusy : Bool
    , diffFrom : String
    , diffTo : String
    , versionDiff : VersionDiffState
    }


type alias Health =
    { status : String
    , total_seeds : Int
    , total_code_seeds : Int
    , total_programs : Int
    , total_roots : Int
    , verified_seeds : Int
    , verified_together_seeds : Int
    , total_downloads : Int
    , toolchains : Int
    }


type alias ClosureVerification =
    { verified_together : Bool
    , same_compiler : Bool
    , compiler_sha256 : String
    , checked_packages : List String
    , transitive_axioms : Int
    , total_proof_holes : Int
    , missing_dependencies : List String
    }


type alias SeedSummary =
    { name : String
    , latest_version : String
    , kind : String
    , description : String
    , license : String
    , repository : String
    , keywords : List String
    , downloads : Int
    , proved : Bool
    , axioms : Int
    , proof_holes : Int
    , tests_passed : Int
    , updated_at : String
    , verified_together : Bool
    , closure_size : Int
    , transitive_axioms : Int
    , proof_tier : String
    , proof_tier_label : String
    , best_speedup_x : Maybe Float
    , best_baseline_name : Maybe String
    , best_ns_per_op : Maybe Float
    , score : Int
    , scoreTenths : Int
    , grade : String
    }


type alias ScoreDimension =
    { score : Int
    , max : Int
    , level : String
    , summary : String
    }


type alias ScoreDimensions =
    { verification : ScoreDimension
    , audit : ScoreDimension
    , rigor : ScoreDimension
    , ecosystem : ScoreDimension
    }


type alias SeedScoreData =
    { seed : String
    , version : String
    , score : Int
    , scoreTenths : Int
    , max_score : Int
    , grade : String
    , proof_tier : String
    , dimensions : ScoreDimensions
    }


type alias SeedSearchResponse =
    { seeds : List SeedSummary
    , total : Int
    }


type alias SeedDetailData =
    { name : String
    , kind : String
    , description : String
    , license : String
    , repository : String
    , keywords : List String
    , downloads : Int
    , latest_version : String
    , readme : String
    , reverse_dependencies : List String
    , versions : List SeedVersion
    , closure : ClosureVerification
    , owner : String
    , score : Maybe SeedScoreData
    }


type alias SeedVersion =
    { version : String
    , edition : String
    , tarball_sha256 : String
    , size_bytes : Int
    , downloads : Int
    , published_at : String
    , dependencies : List Dependency
    , verification : Verification
    }


type alias Dependency =
    { name : String
    , version_req : String
    , optional : Bool
    }


type alias Verification =
    { proved : Bool
    , axioms : Int
    , unproved_modules : Int
    , proof_holes : Int
    , spec_files : Int
    , proof_files : Int
    , tests_passed : Int
    , rattle_version : String
    , compiler_sha256 : String
    , verified_at : String
    , unsafe_blocks : Int
    , extern_fns : Int
    , unconfined_fns : Int
    , core_kernel_verified : Bool
    , mutation_tested : Int
    , mutation_killed : Int
    , mutation_survived : Int
    , couplet_version : String
    , couplet_checked_fns : Int
    , couplet_one_liners : Int
    , couplet_couplets : Int
    , couplet_impossible : Int
    , couplet_draft : Int
    , rattle_guard_version : String
    , rattle_guard_blocking : Int
    , proof_tier : String
    , proof_tier_label : String
    , best_speedup_x : Maybe Float
    , best_baseline_name : Maybe String
    , best_ns_per_op : Maybe Float
    }


type alias Toolchain =
    { version : String
    , target : String
    , rattle_sha256 : String
    , antt_sha256 : String
    , archive_sha256 : String
    , size_bytes : Int
    , downloads : Int
    , published_at : String
    , download_url : String
    , external_url : String
    , build_mode : String
    , source_repo : String
    , credit : String
    , caveat : String
    }


type alias ToolchainResponse =
    { toolchains : List Toolchain }


type alias RebuildHost =
    { cpu_model : String
    , vcpus : Int
    , ram_gb : Float
    , rustc_version : String
    }


type alias RebuildEntry =
    { version : String
    , target : String
    , commit : String
    , rebuilt_by : String
    , expected_rattle_sha256 : String
    , rebuilt_rattle_sha256 : String
    , exact_match : Bool
    , earlier_rattle_compiler_given : Bool
    , finished_at : String
    , elapsed_seconds : Int
    , host : RebuildHost
    }


type alias RebuildsResponse =
    { rebuilds : List RebuildEntry }


type alias CraterPackage =
    { name : String
    , version : String
    , owner_username : Maybe String
    , downloads : Int
    , has_benchmark : Bool
    , stratum : String
    , anthropic_status : String
    , anthropic_grade : String
    , anthropic_spec_score : Int
    , preview4_status : String
    , preview4_ms : Maybe Int
    , preview4_steps : Maybe Int
    , preview4_error : String
    , category : String
    }


type alias CraterFailureBucket =
    { count : Int
    , examples : List String
    }


type alias CraterData =
    { generated_at : String
    , pass_rate_pct : Float
    , total : Int
    , proved : Int
    , refused : Int
    , compile_error : Int
    , timeout : Int
    , skipped : Int
    , median_ms : Int
    , p95_ms : Int
    , min_ms : Int
    , max_ms : Int
    , total_steps : Int
    , failure_buckets : Dict.Dict String CraterFailureBucket
    , packages : List CraterPackage
    }


type alias GoldPackage =
    { rank : Int
    , name : String
    , version : String
    , domain : String
    , description : String
    , repository : String
    , owner : String
    , downloads : Int
    , verified : Bool
    , zero_sorry : Bool
    , spec_score : Int
    , grade : String
    , has_benchmark : Bool
    , benchmark_highlight : String
    , proof_tier : String
    , proof_tier_label : String
    , why_gold : String
    }


type alias GoldData =
    { generated_at : String
    , ecosystem_total_seeds : Int
    , ecosystem_total_versions : Int
    , ecosystem_total_benchmarks : Int
    , ecosystem_total_downloads : Int
    , domain_counts : Dict.Dict String Int
    , packages : List GoldPackage
    }


type RemoteData a
    = NotAsked
    | LoadingState
    | Failure Http.Error
    | Success a


type alias SecurityAdvisory =
    { id : String
    , seed_name : String
    , affected_versions : String
    , patched_versions : Maybe String
    , severity : AdvisorySeverity
    , summary : String
    , details : String
    , cve_id : Maybe String
    , references : List String
    , status : AdvisoryStatus
    , published_by : String
    , published_at : String
    , updated_at : String
    }


type alias UserPublic =
    { id : Int
    , username : String
    , email : String
    , is_admin : Bool
    , created_at : String
    }


type alias UserProfile =
    { id : Int
    , username : String
    , email : String
    , is_admin : Bool
    , created_at : String
    , seeds : List String
    , active_tokens : Int
    }


type alias AuthResponse =
    { user : UserPublic
    , session_token : String
    }


type alias ApiTokenInfo =
    { id : Int
    , name : String
    , token_prefix : String
    , scope : String
    , created_at : String
    , last_used_at : Maybe String
    , revoked_at : Maybe String
    }


type alias CreatedApiToken =
    { id : Int
    , name : String
    , token : String
    , token_prefix : String
    , scope : String
    , created_at : String
    }


type alias ProofItem =
    { file : String
    , declaration : String
    }


type alias SpecFile =
    { file : String
    , content : String
    }


type alias WeakContractFn =
    { file : String
    , name : String
    , strength : String
    , reason : String
    }


type alias ProofSummary =
    { proof_tier : String
    , proof_tier_label : String
    , proof_tier_explanation : String
    , crate_total : Bool
    , has_unsafe : Bool
    , pub_fn_count : Int
    , full_spec_fn_count : Int
    , bounds_only_fn_count : Int
    , vacuous_fn_count : Int
    , total_fn_count : Int
    , never_panics_fn_count : Int
    , unconfined_fn_count : Int
    , guarantees : List String
    , not_proven : List String
    , contract_fns : List ProofItem
    , weak_contract_fns : List WeakContractFn
    , spec_theorems : List ProofItem
    }


type alias BenchmarkEntry =
    { function : String
    , label : String
    , ns_per_op : Float
    , throughput_mb_s : Maybe Float
    , baseline_name : String
    , baseline_ns_per_op : Maybe Float
    , speedup_x : Maybe Float
    }


type alias BenchmarkRun =
    { id : Int
    , seed_name : String
    , seed_version : String
    , submitted_by : String
    , hardware_cpu : String
    , hardware_arch : String
    , hardware_cores : Int
    , hardware_os : String
    , compiler_sha256 : String
    , notes : String
    , entries : List BenchmarkEntry
    , created_at : String
    }


type alias BenchmarksResponse =
    { seed : String
    , benchmarks : List BenchmarkRun
    }


type alias BenchmarkLeaderboardItem =
    { seed_name : String
    , seed_version : String
    , description : String
    , kind : String
    , proof_tier : String
    , proof_tier_label : String
    , proved : Bool
    , function : String
    , label : String
    , ns_per_op : Float
    , throughput_mb_s : Maybe Float
    , baseline_name : String
    , baseline_ns_per_op : Maybe Float
    , speedup_x : Maybe Float
    , benchmarked_fns : Int
    , hardware_cpu : String
    , hardware_arch : String
    , submitted_by : String
    , created_at : String
    }


type alias BenchmarkLeaderboard =
    { total_runs : Int
    , benchmarked_seeds : Int
    , head_to_head_seeds : Int
    , faster_or_par_seeds : Int
    , entries : List BenchmarkLeaderboardItem
    }


type alias SeedInterfaceData =
    { name : String
    , version : String
    , proof_summary : ProofSummary
    , specs : List SpecFile
    , specs_truncated : Bool
    }


type alias SignedCheckpoint =
    { origin : String
    , tree_size : Int
    , root_hash : String
    , key_id : String
    , public_key_hex : String
    , signature_hex : String
    , signed_at : String
    }


type alias LogEntry =
    { seq : Int
    , ts : String
    , kind : String
    , subject : String
    , version : String
    , sha256 : String
    , actor : String
    , leaf_hash : String
    }


type alias LogEntriesResponse =
    { checkpoint : SignedCheckpoint
    , total : Int
    , entries : List LogEntry
    }


type Msg
    = NoOp
    | GotHealth (Result Http.Error Health)
    | GotAllPackages (Result Http.Error SeedSearchResponse)
    | GotSeeds (Result Http.Error SeedSearchResponse)
    | GotSeedDetail (Result Http.Error SeedDetailData)
    | GotSeedInterface (Result Http.Error SeedInterfaceData)
    | GotSeedBenchmarks (Result Http.Error BenchmarksResponse)
    | GotSeedScore (Result Http.Error SeedScoreData)
    | GotLeaderboard (Result Http.Error BenchmarkLeaderboard)
    | BenchQueryChanged String
    | ToggleBenchH2hOnly
    | GotToolchains (Result Http.Error ToolchainResponse)
    | GotTransparencyLog (Result Http.Error LogEntriesResponse)
    | QueryChanged String
    | SubmitSearch
    | ToggleVerifiedOnly
    | ToggleZeroAxiomsOnly
    | KeywordChanged (Maybe String)
    | FilterByKeyword Route String
    | SortChanged SortKey
    | SelectDetailTab DetailTab
    | ToggleClaimPanel
    | NavigateTo Route
    | CopyInstall String
    | CopyDone Bool
    | UrlChanged Url.Url
    | ClickedLink Browser.UrlRequest
    | SelectAuthTab AuthTab
    | AuthUsernameChanged String
    | AuthEmailChanged String
    | AuthPasswordChanged String
    | SubmitAuth
    | GotAuthResult (Result String AuthResponse)
    | GotMe (Result String UserProfile)
    | ClickLogout
    | GotLogout (Result Http.Error ())
    | GotTokens (Result String (List ApiTokenInfo))
    | NewTokenNameChanged String
    | SubmitCreateToken
    | GotCreatedToken (Result String CreatedApiToken)
    | ClickRevokeToken Int
    | GotRevokeToken (Result String Int)
    | ClickDeleteSeed String
    | GotDeleteSeed (Result String String)
    | GotCrater (Result Http.Error CraterData)
    | GotGold (Result Http.Error GoldData)
    | GotRebuilds (Result Http.Error RebuildsResponse)
    | CraterFilterChanged String
    | CraterSearchChanged String
    | GoldDomainFilterChanged String
    | GotAdvisories (Result Http.Error (List SecurityAdvisory))
    | GotSeedAdvisories (Result Http.Error (List SecurityAdvisory))
    | BuilderQueryChanged String
    | BuilderTogglePkg String
    | BuilderApplyPreset (List String)
    | BuilderSelectTab String
    | BuilderClearSelection
    | BuilderCopyShareUrl
    | DiffFromChanged String
    | DiffToChanged String
    | RunVersionDiff String String String
    | GotVersionDiff (Result Http.Error VersionDiffDoc)



-- VERSION DIFF (maraca-version-diff-v1)


type VersionDiffState
    = DiffIdle
    | DiffLoading String String
    | DiffLoaded VersionDiffDoc
    | DiffFailed String


type alias FnContractChange =
    { name : String
    , reasons : List String
    }


type alias CapabilityDiff =
    { capability_escalated : Bool
    , transitive_capability_escalated : Bool
    , from_pure_confined : Bool
    , to_pure_confined : Bool
    , from_transitive_pure_confined : Bool
    , to_transitive_pure_confined : Bool
    , added_unconfined_fns : List String
    , removed_unconfined_fns : List String
    , unconfined_delta : Int
    , unsafe_delta : Int
    , extern_delta : Int
    , foreign_files_delta : Int
    }


type alias ContractDiff =
    { contracts_weakened : Bool
    , added_functions : List String
    , removed_functions : List String
    , weakened_functions : List FnContractChange
    , strengthened_functions : List FnContractChange
    , unchanged_functions : Int
    }


type alias DepEntry =
    { name : String
    , version_req : String
    }


type alias DepChange =
    { name : String
    , from_req : String
    , to_req : String
    }


type alias DepDiff =
    { added : List DepEntry
    , removed : List DepEntry
    , changed : List DepChange
    }


type alias MetadataDiff =
    { from_verification_status : String
    , to_verification_status : String
    , verification_regressed : Bool
    , from_couplet_status : String
    , to_couplet_status : String
    , from_rattle_guard_status : String
    , to_rattle_guard_status : String
    , from_license : String
    , to_license : String
    , license_changed : Bool
    , size_bytes_delta : Int
    }


type alias VersionDiffDoc =
    { schema : String
    , seed : String
    , from_version : String
    , to_version : String
    , upgrade_safe : Bool
    , risk_reasons : List String
    , capability_diff : CapabilityDiff
    , contract_diff : ContractDiff
    , dependency_diff : DepDiff
    , metadata_diff : MetadataDiff
    }



-- DECODERS


andMap : Json.Decoder a -> Json.Decoder (a -> b) -> Json.Decoder b
andMap =
    Json.map2 (|>)


healthDecoder : Json.Decoder Health
healthDecoder =
    Json.succeed Health
        |> andMap (Json.field "status" Json.string)
        |> andMap (Json.field "total_seeds" Json.int)
        |> andMap (Json.oneOf [ Json.field "total_code_seeds" Json.int, Json.field "total_seeds" Json.int ])
        |> andMap (Json.oneOf [ Json.field "total_programs" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "total_roots" Json.int, Json.succeed 0 ])
        |> andMap (Json.field "verified_seeds" Json.int)
        |> andMap (Json.oneOf [ Json.field "verified_together_seeds" Json.int, Json.field "verified_seeds" Json.int ])
        |> andMap (Json.field "total_downloads" Json.int)
        |> andMap (Json.field "toolchains" Json.int)


closureDecoder : Json.Decoder ClosureVerification
closureDecoder =
    Json.succeed ClosureVerification
        |> andMap (Json.field "verified_together" Json.bool)
        |> andMap (Json.field "same_compiler" Json.bool)
        |> andMap (Json.field "compiler_sha256" Json.string)
        |> andMap (Json.field "checked_packages" (Json.list Json.string))
        |> andMap (Json.field "transitive_axioms" Json.int)
        |> andMap (Json.field "total_proof_holes" Json.int)
        |> andMap (Json.field "missing_dependencies" (Json.list Json.string))


seedSummaryDecoder : Json.Decoder SeedSummary
seedSummaryDecoder =
    Json.succeed SeedSummary
        |> andMap (Json.field "name" Json.string)
        |> andMap (Json.field "latest_version" Json.string)
        |> andMap (Json.field "kind" Json.string)
        |> andMap (Json.field "description" Json.string)
        |> andMap (Json.field "license" Json.string)
        |> andMap (Json.field "repository" Json.string)
        |> andMap (Json.field "keywords" (Json.list Json.string))
        |> andMap (Json.field "downloads" Json.int)
        |> andMap (Json.field "proved" Json.bool)
        |> andMap (Json.field "axioms" Json.int)
        |> andMap (Json.field "proof_holes" Json.int)
        |> andMap (Json.field "tests_passed" Json.int)
        |> andMap (Json.field "updated_at" Json.string)
        |> andMap (Json.oneOf [ Json.field "verified_together" Json.bool, Json.field "proved" Json.bool ])
        |> andMap (Json.oneOf [ Json.field "closure_size" Json.int, Json.succeed 1 ])
        |> andMap (Json.oneOf [ Json.field "transitive_axioms" Json.int, Json.field "axioms" Json.int ])
        |> andMap (Json.oneOf [ Json.field "proof_tier" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "proof_tier_label" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "best_speedup_x" (Json.nullable Json.float), Json.succeed Nothing ])
        |> andMap (Json.oneOf [ Json.field "best_baseline_name" (Json.nullable Json.string), Json.succeed Nothing ])
        |> andMap (Json.oneOf [ Json.field "best_ns_per_op" (Json.nullable Json.float), Json.succeed Nothing ])
        |> andMap (Json.oneOf [ Json.field "score" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "score_tenths" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "grade" Json.string, Json.succeed "" ])
        |> Json.map withSummaryTenthsFallback


withSummaryTenthsFallback : SeedSummary -> SeedSummary
withSummaryTenthsFallback s =
    if s.scoreTenths > 0 then
        s

    else
        { s | scoreTenths = Basics.max 0 (s.score * 10) }


seedSearchDecoder : Json.Decoder SeedSearchResponse
seedSearchDecoder =
    Json.map2 SeedSearchResponse
        (Json.field "seeds" (Json.list seedSummaryDecoder))
        (Json.field "total" Json.int)


dependencyDecoder : Json.Decoder Dependency
dependencyDecoder =
    Json.map3 Dependency
        (Json.field "name" Json.string)
        (Json.field "version_req" Json.string)
        (Json.field "optional" Json.bool)


verificationDecoder : Json.Decoder Verification
verificationDecoder =
    Json.succeed Verification
        |> andMap (Json.field "proved" Json.bool)
        |> andMap (Json.field "axioms" Json.int)
        |> andMap (Json.field "unproved_modules" Json.int)
        |> andMap (Json.field "proof_holes" Json.int)
        |> andMap (Json.field "spec_files" Json.int)
        |> andMap (Json.field "proof_files" Json.int)
        |> andMap (Json.field "tests_passed" Json.int)
        |> andMap (Json.field "rattle_version" Json.string)
        |> andMap (Json.field "compiler_sha256" Json.string)
        |> andMap (Json.field "verified_at" Json.string)
        |> andMap (Json.oneOf [ Json.field "unsafe_blocks" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "extern_fns" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "unconfined_fns" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "core_kernel_verified" Json.bool, Json.succeed False ])
        |> andMap (Json.oneOf [ Json.field "mutation_tested" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "mutation_killed" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "mutation_survived" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "couplet_version" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "couplet_checked_fns" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "couplet_one_liners" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "couplet_couplets" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "couplet_impossible" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "couplet_draft" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "rattle_guard_version" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "rattle_guard_blocking" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "proof_tier" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "proof_tier_label" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "best_speedup_x" (Json.nullable Json.float), Json.succeed Nothing ])
        |> andMap (Json.oneOf [ Json.field "best_baseline_name" (Json.nullable Json.string), Json.succeed Nothing ])
        |> andMap (Json.oneOf [ Json.field "best_ns_per_op" (Json.nullable Json.float), Json.succeed Nothing ])


seedVersionDecoder : Json.Decoder SeedVersion
seedVersionDecoder =
    Json.succeed SeedVersion
        |> andMap (Json.field "version" Json.string)
        |> andMap (Json.field "edition" Json.string)
        |> andMap (Json.field "tarball_sha256" Json.string)
        |> andMap (Json.field "size_bytes" Json.int)
        |> andMap (Json.field "downloads" Json.int)
        |> andMap (Json.field "published_at" Json.string)
        |> andMap (Json.field "dependencies" (Json.list dependencyDecoder))
        |> andMap (Json.field "verification" verificationDecoder)


seedDetailDecoder : Json.Decoder SeedDetailData
seedDetailDecoder =
    Json.succeed SeedDetailData
        |> andMap (Json.field "name" Json.string)
        |> andMap (Json.field "kind" Json.string)
        |> andMap (Json.field "description" Json.string)
        |> andMap (Json.field "license" Json.string)
        |> andMap (Json.field "repository" Json.string)
        |> andMap (Json.field "keywords" (Json.list Json.string))
        |> andMap (Json.field "downloads" Json.int)
        |> andMap (Json.field "latest_version" Json.string)
        |> andMap (Json.field "readme" Json.string)
        |> andMap (Json.field "reverse_dependencies" (Json.list Json.string))
        |> andMap (Json.field "versions" (Json.list seedVersionDecoder))
        |> andMap (Json.field "closure" closureDecoder)
        |> andMap (Json.oneOf [ Json.field "owner" Json.string, Json.succeed "maraca-official" ])
        |> andMap (Json.oneOf [ Json.field "score" (Json.nullable seedScoreDecoder), Json.succeed Nothing ])



diffFnContractChangeDecoder : Json.Decoder FnContractChange
diffFnContractChangeDecoder =
    Json.succeed FnContractChange
        |> andMap (Json.field "name" Json.string)
        |> andMap (Json.field "reasons" (Json.list Json.string))


diffFnNameListDecoder : Json.Decoder (List String)
diffFnNameListDecoder =
    Json.list
        (Json.oneOf
            [ Json.field "name" Json.string
            , Json.string
            ]
        )


capabilityDiffDecoder : Json.Decoder CapabilityDiff
capabilityDiffDecoder =
    Json.succeed CapabilityDiff
        |> andMap (Json.field "capability_escalated" Json.bool)
        |> andMap (Json.field "transitive_capability_escalated" Json.bool)
        |> andMap (Json.field "from_pure_confined" Json.bool)
        |> andMap (Json.field "to_pure_confined" Json.bool)
        |> andMap (Json.field "from_transitive_pure_confined" Json.bool)
        |> andMap (Json.field "to_transitive_pure_confined" Json.bool)
        |> andMap (Json.field "added_unconfined_fns" diffFnNameListDecoder)
        |> andMap (Json.field "removed_unconfined_fns" diffFnNameListDecoder)
        |> andMap (Json.field "unconfined_delta" Json.int)
        |> andMap (Json.field "unsafe_delta" Json.int)
        |> andMap (Json.field "extern_delta" Json.int)
        |> andMap (Json.field "foreign_files_delta" Json.int)


contractDiffDecoder : Json.Decoder ContractDiff
contractDiffDecoder =
    Json.succeed ContractDiff
        |> andMap (Json.field "contracts_weakened" Json.bool)
        |> andMap (Json.field "added_functions" diffFnNameListDecoder)
        |> andMap (Json.field "removed_functions" diffFnNameListDecoder)
        |> andMap (Json.field "weakened_functions" (Json.list diffFnContractChangeDecoder))
        |> andMap (Json.field "strengthened_functions" (Json.list diffFnContractChangeDecoder))
        |> andMap (Json.field "unchanged_functions" Json.int)


diffDepEntryDecoder : Json.Decoder DepEntry
diffDepEntryDecoder =
    Json.succeed DepEntry
        |> andMap (Json.field "name" Json.string)
        |> andMap (Json.field "version_req" Json.string)


diffDepChangeDecoder : Json.Decoder DepChange
diffDepChangeDecoder =
    Json.succeed DepChange
        |> andMap (Json.field "name" Json.string)
        |> andMap (Json.field "from_req" Json.string)
        |> andMap (Json.field "to_req" Json.string)


depDiffDecoder : Json.Decoder DepDiff
depDiffDecoder =
    Json.succeed DepDiff
        |> andMap (Json.field "added" (Json.list diffDepEntryDecoder))
        |> andMap (Json.field "removed" (Json.list diffDepEntryDecoder))
        |> andMap (Json.field "changed" (Json.list diffDepChangeDecoder))


metadataDiffDecoder : Json.Decoder MetadataDiff
metadataDiffDecoder =
    Json.succeed MetadataDiff
        |> andMap (Json.field "from_verification_status" Json.string)
        |> andMap (Json.field "to_verification_status" Json.string)
        |> andMap (Json.field "verification_regressed" Json.bool)
        |> andMap (Json.field "from_couplet_status" Json.string)
        |> andMap (Json.field "to_couplet_status" Json.string)
        |> andMap (Json.field "from_rattle_guard_status" Json.string)
        |> andMap (Json.field "to_rattle_guard_status" Json.string)
        |> andMap (Json.field "from_license" Json.string)
        |> andMap (Json.field "to_license" Json.string)
        |> andMap (Json.field "license_changed" Json.bool)
        |> andMap (Json.field "size_bytes_delta" Json.int)


versionDiffDocDecoder : Json.Decoder VersionDiffDoc
versionDiffDocDecoder =
    Json.succeed VersionDiffDoc
        |> andMap (Json.field "schema" Json.string)
        |> andMap (Json.field "seed" Json.string)
        |> andMap (Json.field "from_version" Json.string)
        |> andMap (Json.field "to_version" Json.string)
        |> andMap (Json.field "upgrade_safe" Json.bool)
        |> andMap (Json.field "risk_reasons" (Json.list Json.string))
        |> andMap (Json.field "capability_diff" capabilityDiffDecoder)
        |> andMap (Json.field "contract_diff" contractDiffDecoder)
        |> andMap (Json.field "dependency_diff" depDiffDecoder)
        |> andMap (Json.field "metadata_diff" metadataDiffDecoder)



toolchainDecoder : Json.Decoder Toolchain
toolchainDecoder =
    Json.succeed Toolchain
        |> andMap (Json.field "version" Json.string)
        |> andMap (Json.field "target" Json.string)
        |> andMap (Json.field "rattle_sha256" Json.string)
        |> andMap (Json.field "antt_sha256" Json.string)
        |> andMap (Json.field "archive_sha256" Json.string)
        |> andMap (Json.field "size_bytes" Json.int)
        |> andMap (Json.field "downloads" Json.int)
        |> andMap (Json.field "published_at" Json.string)
        |> andMap (Json.field "download_url" Json.string)
        |> andMap (Json.oneOf [ Json.field "external_url" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "build_mode" Json.string, Json.succeed "prebuilt" ])
        |> andMap (Json.oneOf [ Json.field "source_repo" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "credit" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "caveat" Json.string, Json.succeed "" ])


toolchainResponseDecoder : Json.Decoder ToolchainResponse
toolchainResponseDecoder =
    Json.map ToolchainResponse
        (Json.field "toolchains" (Json.list toolchainDecoder))


userPublicDecoder : Json.Decoder UserPublic
userPublicDecoder =
    Json.succeed UserPublic
        |> andMap (Json.field "id" Json.int)
        |> andMap (Json.field "username" Json.string)
        |> andMap (Json.field "email" Json.string)
        |> andMap (Json.field "is_admin" Json.bool)
        |> andMap (Json.field "created_at" Json.string)


userProfileDecoder : Json.Decoder UserProfile
userProfileDecoder =
    Json.succeed UserProfile
        |> andMap (Json.field "id" Json.int)
        |> andMap (Json.field "username" Json.string)
        |> andMap (Json.field "email" Json.string)
        |> andMap (Json.field "is_admin" Json.bool)
        |> andMap (Json.field "created_at" Json.string)
        |> andMap (Json.field "seeds" (Json.list Json.string))
        |> andMap (Json.field "active_tokens" Json.int)


authResponseDecoder : Json.Decoder AuthResponse
authResponseDecoder =
    Json.map2 AuthResponse
        (Json.field "user" userPublicDecoder)
        (Json.field "session_token" Json.string)


apiTokenInfoDecoder : Json.Decoder ApiTokenInfo
apiTokenInfoDecoder =
    Json.succeed ApiTokenInfo
        |> andMap (Json.field "id" Json.int)
        |> andMap (Json.field "name" Json.string)
        |> andMap (Json.field "token_prefix" Json.string)
        |> andMap (Json.field "scope" Json.string)
        |> andMap (Json.field "created_at" Json.string)
        |> andMap (Json.field "last_used_at" (Json.nullable Json.string))
        |> andMap (Json.field "revoked_at" (Json.nullable Json.string))


createdApiTokenDecoder : Json.Decoder CreatedApiToken
createdApiTokenDecoder =
    Json.succeed CreatedApiToken
        |> andMap (Json.field "id" Json.int)
        |> andMap (Json.field "name" Json.string)
        |> andMap (Json.field "token" Json.string)
        |> andMap (Json.field "token_prefix" Json.string)
        |> andMap (Json.field "scope" Json.string)
        |> andMap (Json.field "created_at" Json.string)


proofItemDecoder : Json.Decoder ProofItem
proofItemDecoder =
    Json.map2 ProofItem
        (Json.field "file" Json.string)
        (Json.field "declaration" Json.string)


specFileDecoder : Json.Decoder SpecFile
specFileDecoder =
    Json.map2 SpecFile
        (Json.field "file" Json.string)
        (Json.field "content" Json.string)


weakContractFnDecoder : Json.Decoder WeakContractFn
weakContractFnDecoder =
    Json.map4 WeakContractFn
        (Json.field "file" Json.string)
        (Json.field "name" Json.string)
        (Json.field "strength" Json.string)
        (Json.field "reason" Json.string)


proofSummaryDecoder : Json.Decoder ProofSummary
proofSummaryDecoder =
    Json.succeed ProofSummary
        |> andMap (Json.oneOf [ Json.field "proof_tier" Json.string, Json.succeed "total_safe" ])
        |> andMap (Json.oneOf [ Json.field "proof_tier_label" Json.string, Json.succeed "Total & Panic-Free" ])
        |> andMap (Json.oneOf [ Json.field "proof_tier_explanation" Json.string, Json.succeed "" ])
        |> andMap (Json.field "crate_total" Json.bool)
        |> andMap (Json.field "has_unsafe" Json.bool)
        |> andMap (Json.field "pub_fn_count" Json.int)
        |> andMap (Json.oneOf [ Json.field "full_spec_fn_count" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "bounds_only_fn_count" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "vacuous_fn_count" Json.int, Json.succeed 0 ])
        |> andMap (Json.field "total_fn_count" Json.int)
        |> andMap (Json.field "never_panics_fn_count" Json.int)
        |> andMap (Json.field "unconfined_fn_count" Json.int)
        |> andMap (Json.field "guarantees" (Json.list Json.string))
        |> andMap (Json.oneOf [ Json.field "not_proven" (Json.list Json.string), Json.succeed [] ])
        |> andMap (Json.field "contract_fns" (Json.list proofItemDecoder))
        |> andMap (Json.oneOf [ Json.field "weak_contract_fns" (Json.list weakContractFnDecoder), Json.succeed [] ])
        |> andMap (Json.field "spec_theorems" (Json.list proofItemDecoder))


benchmarkEntryDecoder : Json.Decoder BenchmarkEntry
benchmarkEntryDecoder =
    Json.succeed BenchmarkEntry
        |> andMap (Json.field "function" Json.string)
        |> andMap (Json.oneOf [ Json.field "label" Json.string, Json.succeed "" ])
        |> andMap (Json.field "ns_per_op" Json.float)
        |> andMap (Json.oneOf [ Json.field "throughput_mb_s" (Json.nullable Json.float), Json.succeed Nothing ])
        |> andMap (Json.oneOf [ Json.field "baseline_name" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "baseline_ns_per_op" (Json.nullable Json.float), Json.succeed Nothing ])
        |> andMap (Json.oneOf [ Json.field "speedup_x" (Json.nullable Json.float), Json.succeed Nothing ])


benchmarkRunDecoder : Json.Decoder BenchmarkRun
benchmarkRunDecoder =
    Json.succeed BenchmarkRun
        |> andMap (Json.field "id" Json.int)
        |> andMap (Json.field "seed_name" Json.string)
        |> andMap (Json.field "seed_version" Json.string)
        |> andMap (Json.field "submitted_by" Json.string)
        |> andMap (Json.field "hardware_cpu" Json.string)
        |> andMap (Json.field "hardware_arch" Json.string)
        |> andMap (Json.field "hardware_cores" Json.int)
        |> andMap (Json.field "hardware_os" Json.string)
        |> andMap (Json.oneOf [ Json.field "compiler_sha256" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "notes" Json.string, Json.succeed "" ])
        |> andMap (Json.field "entries" (Json.list benchmarkEntryDecoder))
        |> andMap (Json.field "created_at" Json.string)


benchmarksResponseDecoder : Json.Decoder BenchmarksResponse
benchmarksResponseDecoder =
    Json.map2 BenchmarksResponse
        (Json.field "seed" Json.string)
        (Json.field "benchmarks" (Json.list benchmarkRunDecoder))


benchmarkLeaderboardItemDecoder : Json.Decoder BenchmarkLeaderboardItem
benchmarkLeaderboardItemDecoder =
    Json.succeed BenchmarkLeaderboardItem
        |> andMap (Json.field "seed_name" Json.string)
        |> andMap (Json.field "seed_version" Json.string)
        |> andMap (Json.oneOf [ Json.field "description" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "kind" Json.string, Json.succeed "lib" ])
        |> andMap (Json.oneOf [ Json.field "proof_tier" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "proof_tier_label" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "proved" Json.bool, Json.succeed False ])
        |> andMap (Json.field "function" Json.string)
        |> andMap (Json.oneOf [ Json.field "label" Json.string, Json.succeed "" ])
        |> andMap (Json.field "ns_per_op" Json.float)
        |> andMap (Json.oneOf [ Json.field "throughput_mb_s" (Json.nullable Json.float), Json.succeed Nothing ])
        |> andMap (Json.oneOf [ Json.field "baseline_name" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "baseline_ns_per_op" (Json.nullable Json.float), Json.succeed Nothing ])
        |> andMap (Json.oneOf [ Json.field "speedup_x" (Json.nullable Json.float), Json.succeed Nothing ])
        |> andMap (Json.oneOf [ Json.field "benchmarked_fns" Json.int, Json.succeed 1 ])
        |> andMap (Json.oneOf [ Json.field "hardware_cpu" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "hardware_arch" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "submitted_by" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "created_at" Json.string, Json.succeed "" ])


benchmarkLeaderboardDecoder : Json.Decoder BenchmarkLeaderboard
benchmarkLeaderboardDecoder =
    Json.succeed BenchmarkLeaderboard
        |> andMap (Json.field "total_runs" Json.int)
        |> andMap (Json.field "benchmarked_seeds" Json.int)
        |> andMap (Json.field "head_to_head_seeds" Json.int)
        |> andMap (Json.field "faster_or_par_seeds" Json.int)
        |> andMap (Json.field "entries" (Json.list benchmarkLeaderboardItemDecoder))


seedInterfaceDecoder : Json.Decoder SeedInterfaceData
seedInterfaceDecoder =
    Json.succeed SeedInterfaceData
        |> andMap (Json.field "name" Json.string)
        |> andMap (Json.field "version" Json.string)
        |> andMap (Json.field "proof_summary" proofSummaryDecoder)
        |> andMap (Json.field "specs" (Json.list specFileDecoder))
        |> andMap (Json.field "specs_truncated" Json.bool)


signedCheckpointDecoder : Json.Decoder SignedCheckpoint
signedCheckpointDecoder =
    Json.succeed SignedCheckpoint
        |> andMap (Json.field "origin" Json.string)
        |> andMap (Json.field "tree_size" Json.int)
        |> andMap (Json.field "root_hash" Json.string)
        |> andMap (Json.field "key_id" Json.string)
        |> andMap (Json.field "public_key_hex" Json.string)
        |> andMap (Json.field "signature_hex" Json.string)
        |> andMap (Json.field "signed_at" Json.string)


logEntryDecoder : Json.Decoder LogEntry
logEntryDecoder =
    Json.succeed LogEntry
        |> andMap (Json.field "seq" Json.int)
        |> andMap (Json.field "ts" Json.string)
        |> andMap (Json.field "kind" Json.string)
        |> andMap (Json.field "subject" Json.string)
        |> andMap (Json.field "version" Json.string)
        |> andMap (Json.field "sha256" Json.string)
        |> andMap (Json.field "actor" Json.string)
        |> andMap (Json.field "leaf_hash" Json.string)


logEntriesResponseDecoder : Json.Decoder LogEntriesResponse
logEntriesResponseDecoder =
    Json.map3 LogEntriesResponse
        (Json.field "checkpoint" signedCheckpointDecoder)
        (Json.field "total" Json.int)
        (Json.field "entries" (Json.list logEntryDecoder))


scoreDimensionDecoder : Json.Decoder ScoreDimension
scoreDimensionDecoder =
    Json.succeed ScoreDimension
        |> andMap (Json.field "score" Json.int)
        |> andMap (Json.field "max" Json.int)
        |> andMap (Json.field "level" Json.string)
        |> andMap (Json.field "summary" Json.string)


scoreDimensionsDecoder : Json.Decoder ScoreDimensions
scoreDimensionsDecoder =
    Json.succeed ScoreDimensions
        |> andMap (Json.field "verification" scoreDimensionDecoder)
        |> andMap (Json.field "audit" scoreDimensionDecoder)
        |> andMap (Json.field "rigor" scoreDimensionDecoder)
        |> andMap (Json.field "ecosystem" scoreDimensionDecoder)


seedScoreDecoder : Json.Decoder SeedScoreData
seedScoreDecoder =
    Json.succeed SeedScoreData
        |> andMap (Json.field "seed" Json.string)
        |> andMap (Json.field "version" Json.string)
        |> andMap (Json.field "score" Json.int)
        |> andMap (Json.oneOf [ Json.field "score_tenths" Json.int, Json.succeed 0 ])
        |> andMap (Json.field "max_score" Json.int)
        |> andMap (Json.field "grade" Json.string)
        |> andMap (Json.field "proof_tier" Json.string)
        |> andMap (Json.field "dimensions" scoreDimensionsDecoder)
        |> Json.map withScoreTenthsFallback


withScoreTenthsFallback : SeedScoreData -> SeedScoreData
withScoreTenthsFallback sc =
    if sc.scoreTenths > 0 then
        sc

    else
        { sc | scoreTenths = Basics.max 0 (sc.score * 10) }


rebuildHostDecoder : Json.Decoder RebuildHost
rebuildHostDecoder =
    Json.succeed RebuildHost
        |> andMap (Json.oneOf [ Json.field "cpu_model" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "vcpus" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "ram_gb" Json.float, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "rustc_version" Json.string, Json.succeed "" ])


rebuildEntryDecoder : Json.Decoder RebuildEntry
rebuildEntryDecoder =
    Json.succeed RebuildEntry
        |> andMap (Json.field "version" Json.string)
        |> andMap (Json.field "target" Json.string)
        |> andMap (Json.field "commit" Json.string)
        |> andMap (Json.oneOf [ Json.field "rebuilt_by" Json.string, Json.succeed "" ])
        |> andMap (Json.field "expected_rattle_sha256" Json.string)
        |> andMap (Json.field "rebuilt_rattle_sha256" Json.string)
        |> andMap (Json.field "exact_match" Json.bool)
        |> andMap (Json.oneOf [ Json.field "earlier_rattle_compiler_given" Json.bool, Json.succeed False ])
        |> andMap (Json.oneOf [ Json.field "finished_at" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "elapsed_seconds" Json.int, Json.succeed 0 ])
        |> andMap (Json.field "host" rebuildHostDecoder)


rebuildsResponseDecoder : Json.Decoder RebuildsResponse
rebuildsResponseDecoder =
    Json.map RebuildsResponse
        (Json.field "rebuilds" (Json.list rebuildEntryDecoder))


craterPackageDecoder : Json.Decoder CraterPackage
craterPackageDecoder =
    Json.succeed CraterPackage
        |> andMap (Json.field "name" Json.string)
        |> andMap (Json.field "version" Json.string)
        |> andMap (Json.oneOf [ Json.field "owner_username" (Json.nullable Json.string), Json.succeed Nothing ])
        |> andMap (Json.oneOf [ Json.field "downloads" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "has_benchmark" Json.bool, Json.succeed False ])
        |> andMap (Json.oneOf [ Json.field "stratum" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "anthropic_status" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "anthropic_grade" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "anthropic_spec_score" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "preview4_status" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "preview4_ms" (Json.nullable Json.int), Json.succeed Nothing ])
        |> andMap (Json.oneOf [ Json.field "preview4_steps" (Json.nullable Json.int), Json.succeed Nothing ])
        |> andMap (Json.oneOf [ Json.field "preview4_error" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "category" Json.string, Json.succeed "" ])


craterFailureBucketDecoder : Json.Decoder CraterFailureBucket
craterFailureBucketDecoder =
    Json.map2 CraterFailureBucket
        (Json.field "count" Json.int)
        (Json.oneOf [ Json.field "examples" (Json.list Json.string), Json.succeed [] ])


craterDataDecoder : Json.Decoder CraterData
craterDataDecoder =
    Json.succeed CraterData
        |> andMap (Json.field "generated_at" Json.string)
        |> andMap (Json.field "pass_rate_pct" Json.float)
        |> andMap (Json.field "totals" (Json.field "total" Json.int))
        |> andMap (Json.field "totals" (Json.field "proved" Json.int))
        |> andMap (Json.field "totals" (Json.field "refused" Json.int))
        |> andMap (Json.oneOf [ Json.field "totals" (Json.field "compile_error" Json.int), Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "totals" (Json.field "timeout" Json.int), Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "totals" (Json.field "skipped" Json.int), Json.succeed 0 ])
        |> andMap (Json.field "proved_timing_ms" (Json.field "median_ms" Json.int))
        |> andMap (Json.field "proved_timing_ms" (Json.field "p95_ms" Json.int))
        |> andMap (Json.oneOf [ Json.field "proved_timing_ms" (Json.field "min_ms" Json.int), Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "proved_timing_ms" (Json.field "max_ms" Json.int), Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "total_steps" Json.int, Json.succeed 0 ])
        |> andMap (Json.field "failure_buckets" (Json.dict craterFailureBucketDecoder))
        |> andMap (Json.field "packages" (Json.list craterPackageDecoder))


advisoryStatusDecoder : Json.Decoder AdvisoryStatus
advisoryStatusDecoder =
    Json.map
        (\s ->
            if String.toLower (String.trim s) == "withdrawn" then
                AdvisoryWithdrawn

            else
                AdvisoryActive
        )
        (Json.oneOf [ Json.field "status" Json.string, Json.succeed "active" ])


advisorySeverityDecoder : Json.Decoder AdvisorySeverity
advisorySeverityDecoder =
    Json.map
        (\s ->
            case String.toLower (String.trim s) of
                "critical" ->
                    SevCritical

                "high" ->
                    SevHigh

                "medium" ->
                    SevMedium

                "moderate" ->
                    SevMedium

                "low" ->
                    SevLow

                _ ->
                    SevUnknown
        )
        (Json.oneOf [ Json.field "severity" Json.string, Json.succeed "unknown" ])


securityAdvisoryDecoder : Json.Decoder SecurityAdvisory
securityAdvisoryDecoder =
    Json.succeed SecurityAdvisory
        |> andMap (Json.oneOf [ Json.field "id" Json.string, Json.succeed "" ])
        |> andMap (Json.field "seed_name" Json.string)
        |> andMap (Json.oneOf [ Json.field "affected_versions" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "patched_versions" (Json.nullable Json.string), Json.succeed Nothing ])
        |> andMap advisorySeverityDecoder
        |> andMap (Json.oneOf [ Json.field "summary" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "details" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "cve_id" (Json.nullable Json.string), Json.succeed Nothing ])
        |> andMap (Json.oneOf [ Json.field "references" (Json.list Json.string), Json.succeed [] ])
        |> andMap advisoryStatusDecoder
        |> andMap (Json.oneOf [ Json.field "published_by" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "published_at" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "updated_at" Json.string, Json.succeed "" ])


advisoriesResponseDecoder : Json.Decoder (List SecurityAdvisory)
advisoriesResponseDecoder =
    Json.field "advisories" (Json.list securityAdvisoryDecoder)


goldPackageDecoder : Json.Decoder GoldPackage
goldPackageDecoder =
    Json.succeed GoldPackage
        |> andMap (Json.field "rank" Json.int)
        |> andMap (Json.field "name" Json.string)
        |> andMap (Json.field "version" Json.string)
        |> andMap (Json.field "domain" Json.string)
        |> andMap (Json.oneOf [ Json.field "description" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "repository" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "owner" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "downloads" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "verified" Json.bool, Json.succeed False ])
        |> andMap (Json.oneOf [ Json.field "zero_sorry" Json.bool, Json.succeed False ])
        |> andMap (Json.oneOf [ Json.field "spec_score" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "grade" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "has_benchmark" Json.bool, Json.succeed False ])
        |> andMap (Json.oneOf [ Json.field "benchmark_highlight" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "proof_tier" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "proof_tier_label" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "why_gold" Json.string, Json.succeed "" ])


goldDataDecoder : Json.Decoder GoldData
goldDataDecoder =
    Json.succeed GoldData
        |> andMap (Json.field "generated_at" Json.string)
        |> andMap (Json.oneOf [ Json.field "ecosystem_stats" (Json.field "total_seeds" Json.int), Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "ecosystem_stats" (Json.field "total_versions" Json.int), Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "ecosystem_stats" (Json.field "total_benchmarks" Json.int), Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "ecosystem_stats" (Json.field "total_seed_downloads" Json.int), Json.succeed 0 ])
        |> andMap (Json.field "gold_standard_top50" (Json.field "domain_counts" (Json.dict Json.int)))
        |> andMap (Json.field "gold_standard_top50" (Json.field "packages" (Json.list goldPackageDecoder)))
