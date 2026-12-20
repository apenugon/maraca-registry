module Types exposing (..)

import Browser
import Browser.Navigation as Nav
import Http
import Json.Decode as Json
import Url


type Route
    = Home
    | SeedsList
    | Programs
    | Roots
    | World
    | SeedDetail String
    | Toolchains
    | QuickStart
    | Account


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
    , detailTab : DetailTab
    , toolchains : List Toolchain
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
    , worldData : Maybe WorldResponse
    , worldCategory : String
    , worldStatusFilter : String
    , worldTierFilter : String
    , worldQuery : String
    , bountyFormOpen : Bool
    , bountyName : String
    , bountyCategory : String
    , bountyTier : String
    , bountyReplaces : String
    , bountyCves : String
    , bountyWhy : String
    , bountyAuthor : String
    , bountyBusy : Bool
    , bountyError : Maybe String
    , bountySuccess : Maybe String
    }


type alias WorldBenchSummary =
    { function : String
    , ns_per_op : Float
    , throughput_mb_s : Maybe Float
    }


type alias WorldTarget =
    { id : String
    , name : String
    , category : String
    , tier : String
    , replaces : String
    , cves : List String
    , why : String
    , maraca_seed : String
    , status : String
    , note : String
    , submitted_by : String
    , claimed_by : String
    , claimed_at : String
    , upvotes : Int
    , agent_prompt_url : String
    , seed_version : Maybe String
    , seed_kind : Maybe String
    , proved : Bool
    , axioms : Int
    , proof_holes : Int
    , repository : Maybe String
    , best_bench : Maybe WorldBenchSummary
    }


type alias WorldResponse =
    { total : Int
    , full_spec : Int
    , verified : Int
    , open : Int
    , moonshots : Int
    , repo_url : String
    , skill_url : String
    , targets : List WorldTarget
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


type alias SeedInterfaceData =
    { name : String
    , version : String
    , proof_summary : ProofSummary
    , specs : List SpecFile
    , specs_truncated : Bool
    }


type Msg
    = NoOp
    | GotHealth (Result Http.Error Health)
    | GotAllPackages (Result Http.Error SeedSearchResponse)
    | GotSeeds (Result Http.Error SeedSearchResponse)
    | GotSeedDetail (Result Http.Error SeedDetailData)
    | GotSeedInterface (Result Http.Error SeedInterfaceData)
    | GotSeedBenchmarks (Result Http.Error BenchmarksResponse)
    | GotToolchains (Result Http.Error ToolchainResponse)
    | QueryChanged String
    | SubmitSearch
    | ToggleVerifiedOnly
    | ToggleZeroAxiomsOnly
    | KeywordChanged (Maybe String)
    | FilterByKeyword Route String
    | SortChanged SortKey
    | SelectDetailTab DetailTab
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
    | GotWorld (Result Http.Error WorldResponse)
    | WorldCategoryChanged String
    | WorldStatusChanged String
    | WorldTierChanged String
    | WorldQueryChanged String
    | ToggleBountyForm
    | BountyNameChanged String
    | BountyCategoryChanged String
    | BountyTierChanged String
    | BountyReplacesChanged String
    | BountyCvesChanged String
    | BountyWhyChanged String
    | BountyAuthorChanged String
    | SubmitBounty
    | GotBountyCreated (Result String String)
    | UpvoteBounty String
    | GotBountyUpvoted (Result Http.Error ( String, Int ))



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


seedInterfaceDecoder : Json.Decoder SeedInterfaceData
seedInterfaceDecoder =
    Json.succeed SeedInterfaceData
        |> andMap (Json.field "name" Json.string)
        |> andMap (Json.field "version" Json.string)
        |> andMap (Json.field "proof_summary" proofSummaryDecoder)
        |> andMap (Json.field "specs" (Json.list specFileDecoder))
        |> andMap (Json.field "specs_truncated" Json.bool)


worldBenchSummaryDecoder : Json.Decoder WorldBenchSummary
worldBenchSummaryDecoder =
    Json.map3 WorldBenchSummary
        (Json.field "function" Json.string)
        (Json.field "ns_per_op" Json.float)
        (Json.oneOf [ Json.field "throughput_mb_s" (Json.nullable Json.float), Json.succeed Nothing ])


worldTargetDecoder : Json.Decoder WorldTarget
worldTargetDecoder =
    Json.succeed WorldTarget
        |> andMap (Json.field "id" Json.string)
        |> andMap (Json.field "name" Json.string)
        |> andMap (Json.field "category" Json.string)
        |> andMap (Json.oneOf [ Json.field "tier" Json.string, Json.succeed "library" ])
        |> andMap (Json.field "replaces" Json.string)
        |> andMap (Json.oneOf [ Json.field "cves" (Json.list Json.string), Json.succeed [] ])
        |> andMap (Json.field "why" Json.string)
        |> andMap (Json.oneOf [ Json.field "maraca_seed" Json.string, Json.succeed "" ])
        |> andMap (Json.field "status" Json.string)
        |> andMap (Json.oneOf [ Json.field "note" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "submitted_by" Json.string, Json.succeed "official" ])
        |> andMap (Json.oneOf [ Json.field "claimed_by" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "claimed_at" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "upvotes" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "agent_prompt_url" Json.string, Json.succeed "" ])
        |> andMap (Json.oneOf [ Json.field "seed_version" (Json.nullable Json.string), Json.succeed Nothing ])
        |> andMap (Json.oneOf [ Json.field "seed_kind" (Json.nullable Json.string), Json.succeed Nothing ])
        |> andMap (Json.oneOf [ Json.field "proved" Json.bool, Json.succeed False ])
        |> andMap (Json.oneOf [ Json.field "axioms" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "proof_holes" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "repository" (Json.nullable Json.string), Json.succeed Nothing ])
        |> andMap (Json.oneOf [ Json.field "best_bench" (Json.nullable worldBenchSummaryDecoder), Json.succeed Nothing ])


worldResponseDecoder : Json.Decoder WorldResponse
worldResponseDecoder =
    Json.succeed WorldResponse
        |> andMap (Json.field "total" Json.int)
        |> andMap (Json.field "full_spec" Json.int)
        |> andMap (Json.field "verified" Json.int)
        |> andMap (Json.field "open" Json.int)
        |> andMap (Json.oneOf [ Json.field "moonshots" Json.int, Json.succeed 0 ])
        |> andMap (Json.oneOf [ Json.field "repo_url" Json.string, Json.succeed "https://github.com/apenugon/rewritetheworld" ])
        |> andMap (Json.oneOf [ Json.field "skill_url" Json.string, Json.succeed "https://maraca.dev/world/skill.md" ])
        |> andMap (Json.field "targets" (Json.list worldTargetDecoder))
