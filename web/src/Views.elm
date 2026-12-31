module Views exposing (builderShareHash, routeToHash, seedDetailDiffHash, view)

import Dict
import Html exposing (..)
import Html.Attributes exposing (..)
import Html.Events exposing (on, onClick, onInput, onSubmit)
import Json.Decode as Decode
import Types exposing (..)
import Url



-- HELPERS


formatCount : Int -> String
formatCount n =
    if n >= 1000000 then
        trimFloat (toFloat n / 1000000) ++ "M"

    else if n >= 1000 then
        trimFloat (toFloat n / 1000) ++ "k"

    else
        String.fromInt n


trimFloat : Float -> String
trimFloat f =
    let
        tenths =
            round (f * 10)

        whole =
            tenths // 10

        frac =
            modBy 10 tenths
    in
    if frac == 0 then
        String.fromInt whole

    else
        String.fromInt whole ++ "." ++ String.fromInt frac


formatBytes : Int -> String
formatBytes b =
    if b >= 1024 * 1024 * 1024 then
        trimFloat (toFloat b / 1024 / 1024 / 1024) ++ " GB"

    else if b >= 1024 * 1024 then
        trimFloat (toFloat b / 1024 / 1024) ++ " MB"

    else if b >= 1024 then
        trimFloat (toFloat b / 1024) ++ " KB"

    else
        String.fromInt b ++ " B"


shortHash : String -> String
shortHash h =
    if String.length h > 16 then
        String.left 16 h ++ "…"

    else
        h


shortTimestamp : String -> String
shortTimestamp ts =
    if String.length ts >= 16 then
        String.left 10 ts ++ " " ++ String.slice 11 16 ts ++ " UTC"

    else
        ts


routeToHash : Route -> String
routeToHash r =
    case r of
        Home ->
            "/"

        SeedsList ->
            "/seeds"

        Rankings ->
            "/rankings"

        Benchmarks ->
            "/benchmarks"

        Programs ->
            "/programs"

        Roots ->
            "/roots"

        Crater ->
            "/crater"

        Gold ->
            "/gold"

        SeedDetail n ->
            "/seeds/" ++ n

        Toolchains ->
            "/toolchains"

        TransparencyLog ->
            "/log"

        QuickStart ->
            "/docs"

        Account ->
            "/tokens"

        AdvisoriesPage ->
            "/advisories"

        BuilderRoute pkgs ->
            builderShareHash pkgs


seedDetailDiffHash : String -> String -> String -> String
seedDetailDiffHash name fromV toV =
    "/seeds/" ++ name ++ "?tab=versions&from=" ++ fromV ++ "&to=" ++ toV


builderShareHash : List String -> String
builderShareHash pkgs =
    let
        joined =
            String.join "," (List.map Url.percentEncode pkgs)
    in
    if String.isEmpty joined then
        "/builder"

    else
        "/builder?pkgs=" ++ joined


stackPresets : List ( String, List String )
stackPresets =
    [ ( "TLS & Crypto", [ "sha256", "rattle_tls_crypto", "rattle_tls_aes" ] )
    , ( "Async & Postgres", [ "rattle_async", "rattle_pg_core", "rattle_migrate" ] )
    , ( "JSON & Formats", [ "rattlery_json", "ini", "url_parts" ] )
    , ( "Verified CLI Tools", [ "merm", "markitdown_rattle", "vhs_rattle" ] )
    ]


installCmdFor : String -> String -> String
installCmdFor kind name =
    if kind == "root" then
        "maraca add --root " ++ name

    else if kind == "bin" then
        "maraca install " ++ name

    else
        "maraca add " ++ name


copySnippet : Maybe String -> String -> Html Msg
copySnippet copiedCmd cmd =
    let
        isCopied =
            copiedCmd == Just cmd
    in
    div [ class "cmd-bar" ]
        [ code [ class "cmd-text" ] [ text cmd ]
        , button
            [ class "cmd-copy"
            , type_ "button"
            , onClick (CopyInstall cmd)
            , title "Copy command"
            ]
            [ text (if isCopied then "Copied" else "Copy") ]
        ]


tierInlineMeta : Bool -> String -> String -> ( String, String, String )
tierInlineMeta proved tier label =
    if not proved || tier == "unproved_bin" then
        ( "proof-inline proof-tier-unproved"
        , "⚠ Unproved"
        , "Compiled without AnTT proofs (proved = false)."
        )

    else
        case tier of
            "full_spec" ->
                ( "proof-inline proof-tier-functional"
                , "★ Full Spec"
                , "Highest tier: 100% of public functions carry value-level AnTT specs with 0 axioms and 0 proof holes."
                )

            "proof_root" ->
                ( "proof-inline proof-tier-root"
                , "⊢ Proof Root"
                , "Pure AnTT mathematical definitions & theorems checked with 0 proof holes."
                )

            "verified_bin" ->
                ( "proof-inline proof-tier-functional"
                , "✓ Verified Binary"
                , "Executable formally proved by Rattle + AnTT with 0 axioms and 0 proof holes."
                )

            "partial_spec" ->
                ( "proof-inline proof-tier-partial"
                , "◐ Partial Spec"
                , if String.isEmpty label then
                    "Bounds/shape contracts or proof mutant survived — not full value-level spec equivalence yet."

                  else
                    label
                )

            "partial_functional" ->
                ( "proof-inline proof-tier-partial-func"
                , "◐ Partial Functional"
                , "Some public functions carry functional ensures contracts; others prove memory safety only."
                )

            "total_safe" ->
                ( "proof-inline proof-tier-total"
                , "✓ Total & Safe"
                , "Termination, memory safety, and overflow freedom proved; no functional ensures contracts yet."
                )

            _ ->
                ( "proof-inline proof-tier-io"
                , "◈ Memory Safe"
                , "Memory and bounds safety proved by Rattle/AnTT; no functional ensures contracts on public functions yet."
                )


bannerTierMeta : Bool -> String -> String -> ( String, String )
bannerTierMeta proved tier label =
    if not proved || tier == "unproved_bin" then
        ( "banner-proof-badge banner-proof-warn", "⚠ Compiled · Unproved" )

    else
        case tier of
            "full_spec" ->
                ( "banner-proof-badge banner-proof-full", "★ Fully Spec-Verified" )

            "proof_root" ->
                ( "banner-proof-badge banner-proof-root", "⊢ AnTT Proof Library" )

            "verified_bin" ->
                ( "banner-proof-badge banner-proof-full", "✓ Verified Binary" )

            "partial_spec" ->
                ( "banner-proof-badge banner-proof-partial"
                , if String.isEmpty label then
                    "◐ Partial Spec"

                  else
                    "◐ " ++ label
                )

            "partial_functional" ->
                ( "banner-proof-badge banner-proof-partial", "◐ Partial Functional Proofs" )

            "total_safe" ->
                ( "banner-proof-badge banner-proof-safe", "✓ Total & Panic-Free" )

            _ ->
                ( "banner-proof-badge banner-proof-safe"
                , if String.isEmpty label then
                    "◈ Memory & Bounds Safe"

                  else
                    "◈ " ++ label
                )


proofInlineSummary : SeedSummary -> Html msg
proofInlineSummary s =
    let
        ( cls, shortLabel, tip ) =
            tierInlineMeta s.proved s.proof_tier s.proof_tier_label

        closureSuffix =
            if s.verified_together && s.closure_size > 1 then
                " · " ++ String.fromInt s.closure_size ++ " pkgs"

            else
                ""

        axSuffix =
            if s.transitive_axioms > 0 then
                " · " ++ String.fromInt s.transitive_axioms ++ " axioms"

            else
                ""

        finalCls =
            if s.transitive_axioms > 0 then
                "proof-inline proof-axioms"

            else
                cls
    in
    span
        [ class finalCls
        , title
            (tip
                ++ (if s.verified_together && s.closure_size > 1 then
                        " Closure verified together (" ++ String.fromInt s.closure_size ++ " packages, same compiler SHA-256)."

                    else
                        ""
                   )
            )
        ]
        [ text (shortLabel ++ closureSuffix ++ axSuffix) ]


proofInline : Verification -> Html msg
proofInline ver =
    let
        ( cls, shortLabel, tip ) =
            tierInlineMeta ver.proved ver.proof_tier ver.proof_tier_label

        axSuffix =
            if ver.axioms > 0 then
                " · " ++ String.fromInt ver.axioms ++ " axioms"

            else
                ""

        finalCls =
            if ver.axioms > 0 then
                "proof-inline proof-axioms"

            else
                cls
    in
    span [ class finalCls, title tip ] [ text (shortLabel ++ axSuffix) ]


kindPill : String -> Html msg
kindPill kind =
    if kind == "root" then
        span [ class "kind-pill kind-root" ] [ text "root" ]

    else if kind == "bin" then
        span [ class "kind-pill kind-bin" ] [ text "program" ]

    else
        span [ class "kind-pill kind-lib" ] [ text "seed" ]



-- SECURITY ADVISORIES


severityMeta : AdvisorySeverity -> ( String, String )
severityMeta sev =
    case sev of
        SevCritical ->
            ( "sev-critical", "Critical" )

        SevHigh ->
            ( "sev-high", "High" )

        SevMedium ->
            ( "sev-medium", "Medium" )

        SevLow ->
            ( "sev-low", "Low" )

        SevUnknown ->
            ( "sev-unknown", "Unknown" )


severityPill : AdvisorySeverity -> Html msg
severityPill sev =
    let
        ( cls, label ) =
            severityMeta sev
    in
    span [ class ("sev-pill " ++ cls) ] [ text label ]


advisoryVersionRange : SecurityAdvisory -> String
advisoryVersionRange a =
    case a.patched_versions of
        Just p ->
            if String.isEmpty (String.trim p) then
                a.affected_versions

            else
                a.affected_versions ++ " → " ++ p

        Nothing ->
            if String.isEmpty a.affected_versions then
                "all versions"

            else
                a.affected_versions


referenceLink : String -> Html msg
referenceLink ref =
    if String.startsWith "http" ref then
        a [ class "adv-ref-link", href ref, target "_blank" ] [ text (String.slice 0 48 ref) ]

    else
        span [ class "adv-ref-id" ] [ text ref ]


advisoryCard : SecurityAdvisory -> Html Msg
advisoryCard adv =
    div [ class "panel advisory-card" ]
        [ div [ class "advisory-card-head" ]
            [ severityPill adv.severity
            , span [ class "advisory-seed-link" ]
                [ a
                    [ class "pkg-name"
                    , href (routeToHash (SeedDetail adv.seed_name))
                    , onClick (NavigateTo (SeedDetail adv.seed_name))
                    ]
                    [ text adv.seed_name ]
                ]
            , case adv.cve_id of
                Just cve ->
                    if String.isEmpty (String.trim cve) then
                        text ""

                    else
                        span [ class "advisory-cve" ] [ text cve ]

                Nothing ->
                    text ""
            , case adv.references of
                [] ->
                    text ""

                refs ->
                    span [ class "advisory-refs" ]
                        (List.map referenceLink (List.take 3 refs))
            ]
        , if String.isEmpty (String.trim adv.summary) then
            text ""

          else
            p [ class "advisory-summary" ] [ text adv.summary ]
        , div [ class "advisory-versions" ]
            [ span [ class "advisory-versions-label" ] [ text "Affected" ]
            , code [ class "advisory-versions-code" ] [ text (advisoryVersionRange adv) ]
            ]
        , if String.isEmpty (String.trim adv.details) || adv.details == adv.summary then
            text ""

          else
            p [ class "advisory-details" ] [ text adv.details ]
        , div [ class "advisory-meta" ]
            [ span []
                [ text "Published "
                , text (if String.isEmpty adv.published_at then "recently" else shortTimestamp adv.published_at)
                ]
            , if String.isEmpty adv.published_by then
                text ""

              else
                span [] [ text (" by " ++ adv.published_by) ]
            ]
        ]


advisoriesView : Data -> Html Msg
advisoriesView model =
    div [ class "container advisories-page" ]
        [ div [ class "advisories-header" ]
            [ h1 [ class "advisories-title" ] [ text "Security Advisories" ]
            , span [ class "advisories-osv-badge" ] [ text "OSV 1.6.0-compatible" ]
            , p [ class "advisories-lead" ]
                [ text "Formally verified dependencies can still carry upstream bugs. maraca.dev publishes security advisories in the open "
                , strong [] [ text "OSV 1.6.0" ]
                , text " format so humans and CI agents can act on them."
                ]
            , div [ class "advisories-api-note" ]
                [ p [ class "side-note" ]
                    [ text "Check your dependency graph from the CLI with "
                    , code [] [ text "maraca audit --online" ]
                    , text ", or query the public JSON API directly:"
                    ]
                , copySnippet model.copiedCmd "curl -s https://maraca.dev/api/v1/advisories"
                , p [ class "advisories-api-sub" ]
                    [ text "Per-seed feed: "
                    , code [] [ text "GET /api/v1/seeds/:name/advisories" ]
                    ]
                ]
            ]
        , case model.advisories of
            Success advs ->
                let
                    active =
                        List.filter (\a -> a.status == AdvisoryActive) advs
                in
                if List.isEmpty active then
                    div [ class "panel advisory-empty-card" ]
                        [ div [ class "advisory-empty-check" ] [ text "✓" ]
                        , h2 [ class "advisory-empty-title" ]
                            [ text "0 active security advisories across 3,500+ verified seeds" ]
                        , p [ class "advisory-empty-sub" ]
                            [ text "Every published seed and its transitive closure is currently clear of known advisories. New advisories appear here the moment they are published — and "
                            , code [] [ text "maraca audit --online" ]
                            , text " fails your build when one affects your lockfile."
                            ]
                        , div [ class "advisory-empty-cmds" ]
                            [ copySnippet model.copiedCmd "maraca audit --online"
                            , copySnippet model.copiedCmd "curl -s https://maraca.dev/api/v1/advisories"
                            ]
                        ]

                else
                    div [ class "advisory-list" ]
                        (List.map advisoryCard active)

            LoadingState ->
                div [ class "state-box" ] [ text "Loading security advisories…" ]

            NotAsked ->
                div [ class "state-box" ] [ text "Loading security advisories…" ]

            Failure _ ->
                div [ class "state-box state-err" ]
                    [ text "Could not load security advisories. Try again, or query the API at "
                    , code [] [ text "/api/v1/advisories" ]
                    , text "."
                    ]
        ]


advisoryBanner : List SecurityAdvisory -> Html Msg
advisoryBanner advs =
    if List.isEmpty advs then
        text ""

    else
        div [ class "advisory-banner-wrap" ]
            [ div [ class "container" ]
                [ div [ class "advisory-banner-row" ]
                    [ span [ class "advisory-banner-pill" ] [ text "⚠ Security Advisories" ]
                    , span [ class "advisory-banner-count" ]
                        [ text
                            (String.fromInt (List.length advs)
                                ++ (if List.length advs == 1 then
                                        " active advisory affects this seed:"

                                    else
                                        " active advisories affect this seed:"
                                    )
                            )
                        ]
                    ]
                , div [ class "advisory-banner-list" ]
                    (List.map
                        (\a ->
                            div [ class "advisory-banner-item" ]
                                [ severityPill a.severity
                                , if String.isEmpty a.summary then
                                    code [ class "advisory-banner-versions" ]
                                        [ text (advisoryVersionRange a) ]

                                  else
                                    span [ class "advisory-banner-summary" ]
                                        [ text (a.summary ++ " (" ++ advisoryVersionRange a ++ ")") ]
                                ]
                        )
                        advs
                    )
                ]
            ]


-- ROOT LAYOUT


view : Data -> Html Msg
view model =
    div [ class "site" ]
        [ topHeader model
        , disclaimerBar
        , main_ [ class "site-main" ] [ pageView model ]
        , footerView model
        ]


disclaimerBar : Html msg
disclaimerBar =
    div [ class "disclaimer-bar" ]
        [ div [ class "disclaimer-inner" ]
            [ span [ class "disclaimer-badge" ] [ text "UNOFFICIAL · RESEARCH PREVIEW" ]
            , span [ class "disclaimer-text" ]
                [ strong [] [ text "Independent community project — not by or affiliated with Anthropic. " ]
                , text "Do not use in production: Rattle, AnTT, and Maraca are unaudited research previews with known holes. "
                , a [ href "https://github.com/anthropics/rattle#security-considerations", target "_blank" ]
                    [ text "Security & threat model ↗" ]
                ]
            ]
        ]


topHeader : Data -> Html Msg
topHeader model =
    header [ class "topbar" ]
        [ div [ class "topbar-inner" ]
            [ a [ class "topbar-brand", href "/", onClick (NavigateTo Home) ]
                [ span [ class "brand-mark" ] []
                , span [ class "brand-word" ] [ text "maraca.dev" ]
                ]
            , Html.form [ class "topbar-search", onSubmit SubmitSearch ]
                [ input
                    [ class "topbar-search-input"
                    , type_ "search"
                    , placeholder "Search seeds and AnTT roots (e.g. fin_money, antt_reals)…"
                    , value model.query
                    , onInput QueryChanged
                    ]
                    []
                , button [ class "topbar-search-btn", type_ "submit" ] [ text "Search" ]
                ]
            , nav [ class "topbar-nav" ]
                [ topLink model.route SeedsList "Seeds"
                , topLink model.route Rankings "Rankings"
                , topLink model.route Benchmarks "Benchmarks"
                , topLink model.route Programs "Programs"
                , topLink model.route Roots "Roots"
                , topLink model.route Crater "Crater"
                , topLink model.route Gold "Gold 50"
                , topLink model.route AdvisoriesPage "Advisories"
                , topLink model.route Toolchains "Toolchains"
                , topLink model.route TransparencyLog "Log"
                , topLink model.route QuickStart "Docs"
                , a [ class "topbar-link topbar-gh", href "https://discord.gg/ZqFTvpWVJ", target "_blank" ] [ text "Discord ↗" ]
                , a
                    [ class "topbar-star"
                    , href "https://github.com/apenugon/maraca"
                    , target "_blank"
                    , rel "noopener"
                    , title "Star maraca on GitHub"
                    ]
                    [ text "★ Star" ]
                , case model.currentUser of
                    Just user ->
                        a
                            [ class ("topbar-account-btn" ++ (if model.route == Account then " topbar-account-active" else ""))
                            , href "/tokens"
                            , onClick (NavigateTo Account)
                            ]
                            [ text ("@" ++ user.username) ]

                    Nothing ->
                        a
                            [ class ("topbar-account-btn" ++ (if model.route == Account then " topbar-account-active" else ""))
                            , href "/tokens"
                            , onClick (NavigateTo Account)
                            ]
                            [ text "Sign In" ]
                ]
            ]
        ]


topLink : Route -> Route -> String -> Html Msg
topLink current target label =
    a
        [ class ("topbar-link" ++ (if current == target then " topbar-link-active" else ""))
        , href (routeToHash target)
        , onClick (NavigateTo target)
        ]
        [ text label ]


pageView : Data -> Html Msg
pageView model =
    case model.route of
        Home ->
            homeView model

        SeedsList ->
            directoryView DirSeeds model

        Rankings ->
            rankingsView model

        Benchmarks ->
            benchmarksLeaderboardView model

        Programs ->
            directoryView DirPrograms model

        Roots ->
            directoryView DirRoots model

        SeedDetail _ ->
            case model.seedDetail of
                Loaded d ->
                    detailView model d

                DetailLoading ->
                    div [ class "container" ] [ div [ class "state-box" ] [ text "Loading package metadata and verification certificate…" ] ]

                NotRequested ->
                    div [ class "container" ] [ div [ class "state-box" ] [ text "Loading package…" ] ]

                DetailFailed _ ->
                    div [ class "container" ] [ div [ class "state-box state-err" ] [ text "Package not found in registry." ] ]

        Toolchains ->
            toolchainsView model

        TransparencyLog ->
            transparencyLogView model

        QuickStart ->
            docsView model

        Account ->
            accountView model

        Crater ->
            craterView model

        Gold ->
            goldView model

        AdvisoriesPage ->
            advisoriesView model

        BuilderRoute _ ->
            builderView model



-- HOME (crates.io + PyPI inspired overview)


homeView : Data -> Html Msg
homeView model =
    let
        h =
            model.health

        codeSeeds =
            List.filter (\s -> s.kind == "lib") model.allPackages

        programSeeds =
            List.filter (\s -> s.kind == "bin") model.allPackages

        featuredNames =
            [ "vhs_rattle"
            , "pbr_rattle"
            , "markitdown_rattle"
            , "moviepy_rattle"
            , "merm"
            , "maraca_planner"
            , "rattle_mlkem"
            , "rattle_serve"
            , "velocity"
            ]

        featuredPrograms =
            featuredNames
                |> List.filterMap (\nm -> List.head (List.filter (\s -> s.name == nm) programSeeds))
                |> List.take 6

        rootLibs =
            List.filter (\s -> s.kind == "root") model.allPackages
    in
    div []
        [ section [ class "hero-band" ]
            [ div [ class "hero-inner" ]
                [ div [ class "hero-left" ]
                    [ h1 [ class "hero-heading" ] [ text "Install Rattle in 30 seconds." ]
                    , p [ class "hero-lead" ]
                        [ a [ class "hero-ext-link", href "https://github.com/anthropics/rattle", target "_blank" ] [ text "Rattle" ]
                        , text " is Anthropic's new Rust-like language where the compiler mathematically proves your code correct down to x86-64 Linux machine code. Building it from source takes 4–6 hours — "
                        , strong [] [ text "maraca" ]
                        , text " downloads the prebuilt compiler, prover, and package manager in one command."
                        ]
                    , div [ class "hero-install-block" ]
                        [ div [ class "hero-install-label" ]
                            [ text "1. Download maraca + Rattle 0.1.0 (x86-64 Linux · macOS Apple Silicon)" ]
                        , copySnippet model.copiedCmd "curl -fsSL https://maraca.dev/install.sh | sh"
                        , div [ class "hero-install-sub" ]
                            [ text "On Linux x86-64: "
                            , strong [] [ text "zero external dependencies" ]
                            , text " (static "
                            , code [] [ text "maraca" ]
                            , text " + static Stage-5 "
                            , code [] [ text "rattle" ]
                            , text " + "
                            , code [] [ text "antt" ]
                            , text "; no Bazel, no gcc, no zstd; ~2s builds). On Apple Silicon macOS: "
                            , strong [] [ text "prebuilt 77 MB bundle" ]
                            , text " via "
                            , a [ class "hero-ext-link", href "https://github.com/jiayaoqijia/rattle-arm", target "_blank" ]
                                [ text "jiayaoqijia/rattle-arm" ]
                            , text " (zero Homebrew, zero Rust, zero Bazel — "
                            , a [ class "hero-ext-link", href "/toolchains", onClick (NavigateTo Toolchains) ]
                                [ text "details" ]
                            , text ")."
                            ]
                        ]
                    , div [ class "hero-links-row" ]
                        [ a [ class "btn-gold", href "/toolchains", onClick (NavigateTo Toolchains) ]
                            [ text "Toolchain Tarball" ]
                        , a [ class "btn-outline-light", href "https://github.com/apenugon/maraca", target "_blank" ]
                            [ text "maraca CLI ↗" ]
                        , a [ class "btn-outline-light", href "/#/builder", onClick (NavigateTo (BuilderRoute [])), title "Pick verified packages and copy ready-to-paste install snippets" ]
                            [ text "Stack Builder" ]
                        , a [ class "btn-outline-light", href "https://github.com/apenugon/maraca-registry", target "_blank" ]
                            [ text "maraca.dev Source ↗" ]
                        , a [ class "btn-outline-light", href "https://github.com/anthropics/rattle", target "_blank" ]
                            [ text "Rattle Repo ↗" ]
                        , a
                            [ class "hero-star-link"
                            , href "https://github.com/apenugon/maraca"
                            , target "_blank"
                            , rel "noopener"
                            , title "Star maraca on GitHub"
                            ]
                            [ text "★ Star maraca on GitHub ↗" ]
                        ]
                    ]
                , div [ class "hero-quickstart-card" ]
                    [ div [ class "hero-qs-head" ]
                        [ span [ class "hero-qs-title" ] [ text "2. Build & prove your first program" ]
                        , a [ class "hero-qs-link", href "/quickstart", onClick (NavigateTo QuickStart) ] [ text "Full guide →" ]
                        ]
                    , pre [ class "hero-qs-code" ]
                        [ code []
                            [ text
                                ("# Create a new Rattle project\n"
                                    ++ "maraca new hello_rattle && cd hello_rattle\n\n"
                                    ++ "# Prove the addition contract & run tests\n"
                                    ++ "maraca shake\n\n"
                                    ++ "# Run your verified binary\n"
                                    ++ "maraca run"
                                )
                            ]
                        ]
                    , div [ class "hero-qs-foot" ]
                        [ span [] [ text "Everything below is already proved & ready to import." ] ]
                    ]
                ]
            ]
        , div [ class "stats-ribbon" ]
            [ div [ class "stats-ribbon-inner" ]
                [ a [ class "ribbon-item", href "/seeds", onClick (NavigateTo SeedsList) ]
                    [ strong [] [ text (String.fromInt h.total_code_seeds) ]
                    , text " Seeds (libraries)"
                    ]
                , span [ class "ribbon-dot" ] [ text "·" ]
                , a [ class "ribbon-item", href "/programs", onClick (NavigateTo Programs) ]
                    [ strong [] [ text (String.fromInt h.total_programs) ]
                    , text " Programs (maraca install)"
                    ]
                , span [ class "ribbon-dot" ] [ text "·" ]
                , a [ class "ribbon-item", href "/roots", onClick (NavigateTo Roots) ]
                    [ strong [] [ text (String.fromInt h.total_roots) ]
                    , text " AnTT Roots"
                    ]
                , span [ class "ribbon-dot" ] [ text "·" ]
                , span [ class "ribbon-item ribbon-ok" ]
                    [ strong [] [ text (String.fromInt h.verified_together_seeds ++ "/" ++ String.fromInt h.total_seeds) ]
                    , text " Verified Together"
                    ]
                , span [ class "ribbon-dot" ] [ text "·" ]
                , span [ class "ribbon-item" ]
                    [ strong [] [ text (formatCount h.total_downloads) ]
                    , text " downloads"
                    ]
                ]
            ]
        , div [ class "container home-body" ]
            [ if List.isEmpty featuredPrograms then
                text ""

              else
                div [ class "dir-panel", style "margin-bottom" "1.25rem" ]
                    [ div [ class "dir-panel-head" ]
                        [ h2 [ class "dir-panel-title" ]
                            [ text "Featured Verified Programs (Zero-Dependency Static Binaries)" ]
                        , a [ class "dir-panel-more", href "/programs", onClick (NavigateTo Programs) ]
                            [ text ("All " ++ String.fromInt (List.length programSeeds) ++ " programs →") ]
                        ]
                    , div [ class "docs-compare-grid", style "padding" "1rem" ]
                        (List.map (featuredProgramCard model.copiedCmd) featuredPrograms)
                    ]
            , case model.leaderboard of
                Just lb ->
                    let
                        topFast =
                            lb.entries
                                |> List.filter (\e -> e.speedup_x /= Nothing)
                                |> List.take 6
                    in
                    if List.isEmpty topFast then
                        text ""

                    else
                        div [ class "dir-panel", style "margin-bottom" "1.25rem" ]
                            [ div [ class "dir-panel-head" ]
                                [ h2 [ class "dir-panel-title" ]
                                    [ text
                                        ("⚡ Speed Benchmarks — "
                                            ++ String.fromInt lb.faster_or_par_seeds
                                            ++ " Formally Verified Seeds Faster Than or Matching Rust & C"
                                        )
                                    ]
                                , a [ class "dir-panel-more", href "/benchmarks", onClick (NavigateTo Benchmarks) ]
                                    [ text ("Full leaderboard (" ++ String.fromInt lb.benchmarked_seeds ++ " seeds) →") ]
                                ]
                            , div [ class "table-wrap" ]
                                [ table [ class "data-table" ]
                                    [ thead []
                                        [ tr []
                                            [ th [] [ text "Seed" ]
                                            , th [] [ text "Function" ]
                                            , th [] [ text "Rattle" ]
                                            , th [] [ text "vs External Library" ]
                                            ]
                                        ]
                                    , tbody [] (List.map homeSpeedRow topFast)
                                    ]
                                ]
                            ]

                Nothing ->
                    text ""
            , div [ class "dir-panel", style "margin-bottom" "1.25rem" ]
                [ div [ class "dir-panel-head" ]
                    [ h2 [ class "dir-panel-title" ] [ text "Why maraca?" ]
                    , a [ class "dir-panel-more", href "/docs", onClick (NavigateTo QuickStart) ]
                        [ text "Architecture, lockfile & policy docs →" ]
                    ]
                , div [ class "docs-compare-grid", style "padding" "1rem" ]
                    [ div [ class "panel docs-concept-card" ]
                        [ div [ class "docs-concept-head" ]
                            [ span [ class "kind-pill kind-lib" ] [ text "native" ]
                            , h3 [ class "docs-concept-title" ] [ text "Zero Runtime Dependencies" ]
                            ]
                        , p [ class "docs-concept-body" ]
                            [ text "Drives "
                            , code [] [ text "rattle" ]
                            , text " and "
                            , code [] [ text "antt" ]
                            , text " natively on Linux x86-64 and Apple Silicon macOS — no Bazel, Homebrew, Rust, Python, or external "
                            , code [] [ text "zstd" ]
                            , text " (~2s incremental builds)."
                            ]
                        ]
                    , div [ class "panel docs-concept-card" ]
                        [ div [ class "docs-concept-head" ]
                            [ span [ class "kind-pill kind-bin" ] [ text "proved" ]
                            , h3 [ class "docs-concept-title" ] [ text "Only Formally Verified Build System" ]
                            ]
                        , p [ class "docs-concept-body" ]
                            [ text "Bazel is not verified — "
                            , strong [] [ text "maraca" ]
                            , text " is the only Rattle build system whose planner, cache invalidation, workspace DAG waves, "
                            , code [] [ text "[policy]" ]
                            , text " audit, and contract diffs are formally proved in Rattle ("
                            , code [] [ text "maraca_core" ]
                            , text " + ELF "
                            , code [] [ text "maraca_planner" ]
                            , text ")."
                            ]
                        ]
                    , div [ class "panel docs-concept-card" ]
                        [ div [ class "docs-concept-head" ]
                            [ span [ class "kind-pill kind-root" ] [ text "lockfile" ]
                            , h3 [ class "docs-concept-title" ] [ text "Proof-Pinned maraca.lock" ]
                            ]
                        , p [ class "docs-concept-body" ]
                            [ text "Pins exact versions, tarball/Git SHA-256 checksums, proof certificates, and Stage-5 compiler SHA-256. Enforce zero drift in CI via "
                            , code [] [ text "maraca lock --check" ]
                            , text ", "
                            , code [] [ text "--locked" ]
                            , text ", and offline "
                            , code [] [ text "--frozen" ]
                            , text "."
                            ]
                        ]
                    , div [ class "panel docs-concept-card" ]
                        [ div [ class "docs-concept-head" ]
                            [ span [ class "kind-pill kind-lib" ] [ text "policy" ]
                            , h3 [ class "docs-concept-title" ] [ text "Call-Site [policy] Auditing" ]
                            ]
                        , p [ class "docs-concept-body" ]
                            [ text "Default "
                            , code [] [ text "used_functional" ]
                            , text " policy lets you safely adopt partially verified crates as long as every function you call has AnTT contracts — or tighten to "
                            , code [] [ text "strict" ]
                            , text " + "
                            , code [] [ text "--recheck-core" ]
                            , text "."
                            ]
                        ]
                    , div [ class "panel docs-concept-card" ]
                        [ div [ class "docs-concept-head" ]
                            [ span [ class "kind-pill kind-bin" ] [ text "semver" ]
                            , h3 [ class "docs-concept-title" ] [ text "Proof-Checked SemVer" ]
                            ]
                        , p [ class "docs-concept-body" ]
                            [ code [] [ text "maraca diff --fail-on-weakening" ]
                            , text " and "
                            , code [] [ text "maraca update" ]
                            , text " automatically block dependency upgrades that weaken "
                            , code [] [ text "ensures" ]
                            , text ", add "
                            , code [] [ text "requires" ]
                            , text ", or introduce vacuous specs."
                            ]
                        ]
                    , div [ class "panel docs-concept-card" ]
                        [ div [ class "docs-concept-head" ]
                            [ span [ class "kind-pill kind-root" ] [ text "agents" ]
                            , h3 [ class "docs-concept-title" ] [ text "Built for Humans & Swarms" ]
                            ]
                        , p [ class "docs-concept-body" ]
                            [ text "Native 9-tool MCP server ("
                            , code [] [ text "maraca mcp" ]
                            , text "), "
                            , code [] [ text "[workspace]" ]
                            , text " parallel swarm waves ("
                            , code [] [ text "maraca plan --json" ]
                            , text "), "
                            , code [] [ text "apenugon/setup-maraca@v1" ]
                            , text ", and "
                            , code [] [ text "MARACA_RATTLE_DIR" ]
                            , text " BYO compiler."
                            ]
                        ]
                    ]
                ]
            , div [ class "dir-panel", style "margin-bottom" "1.25rem" ]
                [ div [ class "dir-panel-head" ]
                    [ h2 [ class "dir-panel-title" ] [ text "Zero-Trust Registry Verification — What maraca.dev Checks on Every Publish" ]
                    , a [ class "dir-panel-more", href "/docs", onClick (NavigateTo QuickStart) ]
                        [ text "Verification tiers & --mutate →" ]
                    ]
                , div [ class "docs-compare-grid", style "padding" "1rem" ]
                    [ div [ class "panel docs-concept-card" ]
                        [ div [ class "docs-concept-head" ]
                            [ span [ class "kind-pill kind-lib", style "flex-shrink" "0" ] [ text "01" ]
                            , h3 [ class "docs-concept-title" ] [ text "Offline Sandbox Re-Build" ]
                            ]
                        , p [ class "docs-concept-body" ]
                            [ text "We never trust client-submitted badges. Every publish is unpacked in a network-disabled, memory- and time-capped sandbox, recompiled from source, proved by Rattle + AnTT, and unit-tested before acceptance." ]
                        ]
                    , div [ class "panel docs-concept-card" ]
                        [ div [ class "docs-concept-head" ]
                            [ span [ class "kind-pill kind-bin", style "flex-shrink" "0" ] [ text "02" ]
                            , h3 [ class "docs-concept-title" ] [ text "Transitive Closure Pinning" ]
                            ]
                        , p [ class "docs-concept-body" ]
                            [ text "Every package and all transitive dependencies are staged together and verified under the identical Stage-5 compiler SHA-256 ("
                            , strong [] [ text "✓ Verified Together (N)" ]
                            , text "), ruling out interface skew."
                            ]
                        ]
                    , div [ class "panel docs-concept-card" ]
                        [ div [ class "docs-concept-head" ]
                            [ span [ class "kind-pill kind-root", style "flex-shrink" "0" ] [ text "03" ]
                            , h3 [ class "docs-concept-title" ] [ text "Zero Axioms & Zero Holes Gate" ]
                            ]
                        , p [ class "docs-concept-body" ]
                            [ text "Every "
                            , code [] [ text ".antt" ]
                            , text " file in "
                            , code [] [ text "specs/" ]
                            , text ", "
                            , code [] [ text "proofs/" ]
                            , text ", and "
                            , code [] [ text "lemmas/" ]
                            , text " is statically audited for admitted axioms, "
                            , code [] [ text "?" ]
                            , text " proof holes, and unproved modules — any hole rejects the upload."
                            ]
                        ]
                    , div [ class "panel docs-concept-card" ]
                        [ div [ class "docs-concept-head" ]
                            [ span [ class "kind-pill kind-lib", style "flex-shrink" "0" ] [ text "04" ]
                            , h3 [ class "docs-concept-title" ] [ text "Value-Level Spec Grading" ]
                            ]
                        , p [ class "docs-concept-body" ]
                            [ text "No inflated badges. Every "
                            , code [] [ text "pub fn" ]
                            , text " is graded against "
                            , code [] [ text "specs/*.antt" ]
                            , text " to separate "
                            , strong [] [ text "★ Fully Spec-Verified" ]
                            , text " from "
                            , strong [] [ text "◐ Partial (Bounds & Safety)" ]
                            , text ", listing every weak function publicly."
                            ]
                        ]
                    , div [ class "panel docs-concept-card" ]
                        [ div [ class "docs-concept-head" ]
                            [ span [ class "kind-pill kind-bin", style "flex-shrink" "0" ] [ text "05" ]
                            , h3 [ class "docs-concept-title" ] [ text "Proof Mutation Testing" ]
                            ]
                        , p [ class "docs-concept-body" ]
                            [ text "Run "
                            , code [] [ text "maraca shake --mutate" ]
                            , text " to sabotage every "
                            , code [] [ text "pub fn" ]
                            , text " body ("
                            , code [] [ text "false" ]
                            , text ", "
                            , code [] [ text "None" ]
                            , text ", "
                            , code [] [ text "0" ]
                            , text ", flipped ops) under AnTT — proving your contracts reject broken code."
                            ]
                        ]
                    , div [ class "panel docs-concept-card" ]
                        [ div [ class "docs-concept-head" ]
                            [ span [ class "kind-pill kind-root", style "flex-shrink" "0" ] [ text "06" ]
                            , h3 [ class "docs-concept-title" ] [ text "Transparent Scope Disclosure" ]
                            ]
                        , p [ class "docs-concept-body" ]
                            [ text "Every package page separates what AnTT mathematically proved from what remains outside the kernel ("
                            , code [] [ text "#[unconfined]" ]
                            , text " syscalls, bounds-only functions, or tests) so you audit trust in seconds."
                            ]
                        ]
                    ]
                ]
            , if List.isEmpty programSeeds then
                text ""

              else
                div [ class "dir-panel", style "margin-bottom" "1.25rem" ]
                    [ div [ class "dir-panel-head" ]
                        [ h2 [ class "dir-panel-title" ] [ text "Runnable Rattle Programs (built from source via maraca install)" ]
                        , a [ class "dir-panel-more", href "/programs", onClick (NavigateTo Programs) ]
                            [ text ("View all " ++ String.fromInt (List.length programSeeds) ++ " →") ]
                        ]
                    , div [ class "pkg-list" ]
                        (List.map compactRow (List.take 6 programSeeds))
                    ]
            , div [ class "home-columns" ]
                [ div [ class "dir-panel" ]
                    [ div [ class "dir-panel-head" ]
                        [ h2 [ class "dir-panel-title" ] [ text "Verified Rattle Seeds" ]
                        , a [ class "dir-panel-more", href "/seeds", onClick (NavigateTo SeedsList) ]
                            [ text ("View all " ++ String.fromInt (List.length codeSeeds) ++ " →") ]
                        ]
                    , div [ class "pkg-list" ]
                        (if List.isEmpty codeSeeds then
                            [ div [ class "pkg-empty" ] [ text "Loading seeds…" ] ]

                         else
                            List.map compactRow (List.take 9 codeSeeds)
                        )
                    ]
                , div [ class "dir-panel" ]
                    [ div [ class "dir-panel-head" ]
                        [ h2 [ class "dir-panel-title" ] [ text "AnTT Mathlib & Logic Roots" ]
                        , a [ class "dir-panel-more", href "/roots", onClick (NavigateTo Roots) ]
                            [ text ("View all " ++ String.fromInt (List.length rootLibs) ++ " →") ]
                        ]
                    , div [ class "pkg-list" ]
                        (if List.isEmpty rootLibs then
                            [ div [ class "pkg-empty" ] [ text "Loading AnTT roots…" ] ]

                         else
                            List.map compactRow (List.take 9 rootLibs)
                        )
                    ]
                ]
            , section [ class "topics-section" ]
                [ div [ class "dir-panel-head" ]
                    [ h2 [ class "dir-panel-title" ] [ text "Browse by Topic" ]
                    ]
                , div [ class "topics-grid" ]
                    [ topicTile SeedsList "finance" "Verified money, ledgers & settlement"
                    , topicTile SeedsList "allocation" "Hamilton largest-remainder proofs"
                    , topicTile SeedsList "ledger" "Double-entry AllCurZero invariants"
                    , topicTile SeedsList "lots" "FIFO / LIFO / HIFO cost basis"
                    , topicTile Roots "mathlib" "Core AnTT stdlib, algebra & analysis"
                    , topicTile Roots "cubical" "Cubical HoTT, HITs & univalence"
                    , topicTile Roots "reals" "Constructive & classical real numbers"
                    , topicTile Roots "seplogic" "Iris separation logic & ownership"
                    ]
                ]
            ]
        ]


featuredProgramCard : Maybe String -> SeedSummary -> Html Msg
featuredProgramCard copiedCmd s =
    let
        shortDesc =
            if String.length s.description > 118 then
                String.left 115 s.description ++ "…"

            else
                s.description
    in
    div [ class "panel docs-concept-card", style "display" "flex", style "flex-direction" "column", style "justify-content" "space-between", style "gap" "8px" ]
        [ div []
            [ div [ class "docs-concept-head", style "justify-content" "space-between", style "margin-bottom" "6px" ]
                [ a
                    [ href ("#/seeds/" ++ s.name)
                    , onClick (NavigateTo (SeedDetail s.name))
                    , style "text-decoration" "none"
                    ]
                    [ h3 [ class "docs-concept-title" ] [ text s.name ] ]
                , proofInlineSummary s
                ]
            , p [ class "docs-concept-body", style "margin-bottom" "8px", style "font-size" "13px" ]
                [ text shortDesc ]
            ]
        , copySnippet copiedCmd ("maraca install " ++ s.name)
        ]


heroStat : String -> String -> String -> Html msg
heroStat num label sub =
    div [ class "hero-stat" ]
        [ div [ class "hero-stat-num" ] [ text num ]
        , div [ class "hero-stat-meta" ]
            [ div [ class "hero-stat-label" ] [ text label ]
            , div [ class "hero-stat-sub" ] [ text sub ]
            ]
        ]


compactRow : SeedSummary -> Html Msg
compactRow s =
    a [ class "compact-row", href (routeToHash (SeedDetail s.name)), onClick (NavigateTo (SeedDetail s.name)) ]
        [ div [ class "compact-row-main" ]
            [ div [ class "compact-row-top" ]
                [ span [ class "pkg-name" ] [ text s.name ]
                , span [ class "pkg-ver" ] [ text ("v" ++ s.latest_version) ]
                , proofInlineSummary s
                , speedPillSummary s
                ]
            , p [ class "compact-row-desc" ] [ text s.description ]
            ]
        , div [ class "compact-row-right" ]
            [ span [ class "row-stat-primary" ]
                [ text
                    (if s.kind == "root" then
                        formatCount s.tests_passed ++ " decls"

                     else
                        String.fromInt s.tests_passed ++ " tests"
                    )
                ]
            , span [ class "row-stat-sub" ] [ text (formatCount s.downloads ++ " dl") ]
            ]
        ]


topicTile : Route -> String -> String -> Html Msg
topicTile targetRoute kw desc =
    button
        [ class "topic-tile"
        , type_ "button"
        , onClick (FilterByKeyword targetRoute kw)
        ]
        [ span [ class "topic-name" ] [ text ("#" ++ kw) ]
        , span [ class "topic-desc" ] [ text desc ]
        ]



-- DIRECTORY VIEW (crates.io/crates & PyPI search list)


rankingsView : Data -> Html Msg
rankingsView model =
    let
        aPlusCount =
            model.allPackages |> List.filter (\s -> s.grade == "A+") |> List.length

        aCount =
            model.allPackages |> List.filter (\s -> s.grade == "A") |> List.length

        bCount =
            model.allPackages |> List.filter (\s -> s.grade == "B") |> List.length

        cdCount =
            model.allPackages |> List.filter (\s -> s.grade == "C" || s.grade == "D") |> List.length

        filtered =
            model.seeds
                |> (\xs ->
                        if model.zeroAxiomsOnly then
                            List.filter (\s -> s.transitive_axioms == 0) xs

                        else
                            xs
                   )
    in
    div [ class "container dir-page" ]
        [ div [ class "dir-header" ]
            [ div []
                [ h1 [ class "dir-title" ] [ text "Quality Score Rankings" ]
                , p [ class "dir-sub" ]
                    [ text "Every Rattle package scored 0–100 on Verification (/45), Audit & Closure (/25), Rigor & Benchmarks (/15), and Ecosystem (/15) — with score_tenths 0–1000 tenths precision for tie-free ranking. "
                    , a [ href "/api/v1/rankings?sort=score", target "_blank" ] [ text "JSON API ↗" ]
                    ]
                ]
            , div [ style "min-width" "260px" ]
                [ copySnippet model.copiedCmd "maraca rankings --limit 25" ]
            ]
        , div [ class "stats-ribbon", style "margin-bottom" "1.25rem", style "border-radius" "8px" ]
            [ div [ class "stats-ribbon-inner" ]
                [ span [ class "ribbon-item" ]
                    [ span [ class "score-pill score-pill-a", style "margin-right" "0.4rem" ] [ text "A+" ]
                    , strong [] [ text (String.fromInt aPlusCount) ]
                    , text " (90–100)"
                    ]
                , span [ class "ribbon-dot" ] [ text "·" ]
                , span [ class "ribbon-item" ]
                    [ span [ class "score-pill score-pill-a", style "margin-right" "0.4rem" ] [ text "A" ]
                    , strong [] [ text (String.fromInt aCount) ]
                    , text " (80–89)"
                    ]
                , span [ class "ribbon-dot" ] [ text "·" ]
                , span [ class "ribbon-item" ]
                    [ span [ class "score-pill score-pill-b", style "margin-right" "0.4rem" ] [ text "B" ]
                    , strong [] [ text (String.fromInt bCount) ]
                    , text " (65–79)"
                    ]
                , span [ class "ribbon-dot" ] [ text "·" ]
                , span [ class "ribbon-item" ]
                    [ span [ class "score-pill score-pill-c", style "margin-right" "0.4rem" ] [ text "C/D" ]
                    , strong [] [ text (String.fromInt cdCount) ]
                    , text " (<65)"
                    ]
                , span [ class "ribbon-dot" ] [ text "·" ]
                , span [ class "ribbon-item" ]
                    [ strong [] [ text (String.fromInt (List.length filtered)) ]
                    , text " ranked packages"
                    ]
                ]
            ]
        , div
            [ class "dir-toolbar"
            , style "margin-bottom" "1rem"
            , style "display" "flex"
            , style "justify-content" "space-between"
            , style "align-items" "center"
            , style "flex-wrap" "wrap"
            , style "gap" "0.75rem"
            ]
            [ div [ class "dir-toolbar-left" ]
                [ label [ class "check-label" ]
                    [ input
                        [ type_ "checkbox"
                        , checked model.verifiedOnly
                        , onClick ToggleVerifiedOnly
                        ]
                        []
                    , text " Proved only"
                    ]
                , label [ class "check-label", style "margin-left" "1rem" ]
                    [ input
                        [ type_ "checkbox"
                        , checked model.zeroAxiomsOnly
                        , onClick ToggleZeroAxiomsOnly
                        ]
                        []
                    , text " 0 transitive axioms"
                    ]
                ]
            , div [ class "dir-toolbar-right" ]
                [ a [ class "filter-link", href "/seeds", onClick (NavigateTo SeedsList) ] [ text "Browse all seeds →" ] ]
            ]
        , div [ class "results-list" ]
            (if List.isEmpty filtered then
                [ div [ class "state-box" ] [ text "Loading quality score rankings…" ] ]

             else
                List.indexedMap
                    (\idx s ->
                        div [ style "display" "flex", style "align-items" "stretch", style "gap" "0.65rem" ]
                            [ div
                                [ style "min-width" "3.1rem"
                                , style "display" "flex"
                                , style "align-items" "center"
                                , style "justify-content" "center"
                                , style "font-weight" "700"
                                , style "font-size" "0.95rem"
                                , style "color" (if idx < 3 then "#b45309" else "#64748b")
                                ]
                                [ text ("#" ++ String.fromInt (idx + 1)) ]
                            , div [ style "flex" "1", style "min-width" "0" ]
                                [ fullListRow model.copiedCmd s ]
                            ]
                    )
                    (List.take 100 filtered)
            )
        ]


type DirMode
    = DirSeeds
    | DirPrograms
    | DirRoots


directoryView : DirMode -> Data -> Html Msg
directoryView mode model =
    let
        filtered =
            if model.zeroAxiomsOnly then
                List.filter (\s -> s.transitive_axioms == 0) model.seeds

            else
                model.seeds

        keywords =
            case mode of
                DirRoots ->
                    [ "mathlib", "cubical", "reals", "algebra", "solver", "seplogic", "rattle", "semantics", "floats" ]

                DirPrograms ->
                    [ "cli", "security", "compression", "solver", "video", "audit", "seccomp" ]

                DirSeeds ->
                    [ "finance", "crypto", "kernel", "parser", "compression", "http", "json", "verified" ]

        heading =
            case mode of
                DirRoots ->
                    "AnTT Roots — Pure Proof & Mathlib Libraries"

                DirPrograms ->
                    "Rattle Programs"

                DirSeeds ->
                    "Verified Rattle Seeds"

        sub =
            case mode of
                DirRoots ->
                    "Pure .antt proof libraries checked directly by AnTT. Roots grow from seeds."

                DirPrograms ->
                    "Runnable Rattle programs compiled & verified locally from source via `maraca install <name>`."

                DirSeeds ->
                    "Proof-carrying Rattle libraries with machine-checked contracts, ready to add with `maraca add <name>`."

        unitLabel =
            case mode of
                DirRoots ->
                    " roots"

                DirPrograms ->
                    " programs"

                DirSeeds ->
                    " seeds"
    in
    div [ class "container dir-page" ]
        [ div [ class "dir-header" ]
            [ div []
                [ h1 [ class "dir-title" ] [ text heading ]
                , p [ class "dir-sub" ] [ text sub ]
                ]
            ]
        , div [ class "dir-layout" ]
            [ aside [ class "dir-sidebar" ]
                [ div [ class "filter-box" ]
                    [ h3 [ class "filter-title" ] [ text "Package Type" ]
                    , div [ class "filter-links" ]
                        [ a
                            [ class ("filter-link" ++ (if mode == DirSeeds then " filter-link-active" else ""))
                            , href "/seeds"
                            , onClick (NavigateTo SeedsList)
                            ]
                            [ span [] [ text "Rattle Seeds" ]
                            , span [ class "filter-count" ] [ text (String.fromInt model.health.total_code_seeds) ]
                            ]
                        , a
                            [ class ("filter-link" ++ (if mode == DirPrograms then " filter-link-active" else ""))
                            , href "/programs"
                            , onClick (NavigateTo Programs)
                            ]
                            [ span [] [ text "Programs" ]
                            , span [ class "filter-count" ] [ text (String.fromInt model.health.total_programs) ]
                            ]
                        , a
                            [ class ("filter-link" ++ (if mode == DirRoots then " filter-link-active" else ""))
                            , href "/roots"
                            , onClick (NavigateTo Roots)
                            ]
                            [ span [] [ text "AnTT Roots" ]
                            , span [ class "filter-count" ] [ text (String.fromInt model.health.total_roots) ]
                            ]
                        ]
                    ]
                , div [ class "filter-box" ]
                    [ h3 [ class "filter-title" ] [ text "Verification" ]
                    , label [ class "check-row" ]
                        [ input [ type_ "checkbox", checked model.verifiedOnly, onClick ToggleVerifiedOnly ] []
                        , span [] [ text "Machine-checked only" ]
                        ]
                    , label [ class "check-row" ]
                        [ input [ type_ "checkbox", checked model.zeroAxiomsOnly, onClick ToggleZeroAxiomsOnly ] []
                        , span [] [ text "Zero axioms only" ]
                        ]
                    ]
                , div [ class "filter-box" ]
                    [ h3 [ class "filter-title" ] [ text "Keywords" ]
                    , div [ class "filter-links" ]
                        (button
                            [ class ("filter-link" ++ (if model.keyword == Nothing then " filter-link-active" else ""))
                            , type_ "button"
                            , onClick (KeywordChanged Nothing)
                            ]
                            [ text "All topics" ]
                            :: List.map
                                (\kw ->
                                    button
                                        [ class ("filter-link" ++ (if model.keyword == Just kw then " filter-link-active" else ""))
                                        , type_ "button"
                                        , onClick (KeywordChanged (if model.keyword == Just kw then Nothing else Just kw))
                                        ]
                                        [ text ("#" ++ kw) ]
                                )
                                keywords
                        )
                    ]
                ]
            , div [ class "dir-results" ]
                [ div [ class "results-bar" ]
                    [ span [ class "results-count" ]
                        [ text
                            ("Showing "
                                ++ String.fromInt (List.length filtered)
                                ++ unitLabel
                                ++ (case model.keyword of
                                        Just kw ->
                                            " tagged #" ++ kw

                                        Nothing ->
                                            ""
                                   )
                            )
                        ]
                    , div [ class "sort-wrap" ]
                        [ span [ class "sort-label" ] [ text "Sort by" ]
                        , select
                            [ class "sort-select"
                            , on "change" (Decode.map sortFromString (Decode.at [ "target", "value" ] Decode.string))
                            ]
                            [ option [ value "downloads", selected (model.sort == ByDownloads) ] [ text "Most Downloaded" ]
                            , option [ value "score", selected (model.sort == ByScore) ] [ text "Highest Quality Score" ]
                            , option [ value "speed", selected (model.sort == BySpeed) ] [ text "Fastest vs Rust/C" ]
                            , option [ value "name", selected (model.sort == ByName) ] [ text "Alphabetical" ]
                            , option [ value "updated", selected (model.sort == ByUpdated) ] [ text "Recently Updated" ]
                            ]
                        ]
                    ]
                , if List.isEmpty filtered then
                    div [ class "state-box" ] [ text "No matching packages found." ]

                  else
                    div [ class "results-list" ]
                        (List.map (fullListRow model.copiedCmd) filtered)
                ]
            ]
        ]


fullListRow : Maybe String -> SeedSummary -> Html Msg
fullListRow copiedCmd s =
    let
        cmd =
            installCmdFor s.kind s.name
    in
    div [ class "list-row" ]
        [ div [ class "list-row-left" ]
            [ div [ class "list-row-title" ]
                [ a [ class "pkg-name-lg", href (routeToHash (SeedDetail s.name)), onClick (NavigateTo (SeedDetail s.name)) ]
                    [ text s.name ]
                , span [ class "pkg-ver" ] [ text ("v" ++ s.latest_version) ]
                , kindPill s.kind
                , proofInlineSummary s
                , scorePillSummary s.score s.scoreTenths s.grade
                , speedPillSummary s
                ]
            , p [ class "list-row-desc" ] [ text s.description ]
            , div [ class "list-row-meta" ]
                [ span [ class "meta-item" ] [ text s.license ]
                , div [ class "kw-inline-list" ]
                    (List.map (\k -> span [ class "kw-pill" ] [ text ("#" ++ k) ]) s.keywords)
                ]
            ]
        , div [ class "list-row-right" ]
            [ div [ class "row-stats-stack" ]
                [ div [ class "row-metric" ]
                    [ strong []
                        [ text
                            (if s.kind == "root" then
                                formatCount s.tests_passed

                             else
                                String.fromInt s.tests_passed
                            )
                        ]
                    , span [] [ text (if s.kind == "root" then " declarations" else " tests") ]
                    ]
                , div [ class "row-metric" ]
                    [ strong [] [ text (formatCount s.downloads) ]
                    , span [] [ text " downloads" ]
                    ]
                ]
            , button
                [ class "row-copy-btn"
                , type_ "button"
                , onClick (CopyInstall cmd)
                , title ("Copy `" ++ cmd ++ "`")
                ]
                [ text (if copiedCmd == Just cmd then "Copied ✓" else "Copy install") ]
            ]
        ]


sortFromString : String -> Msg
sortFromString v =
    case v of
        "score" ->
            SortChanged ByScore

        "speed" ->
            SortChanged BySpeed

        "name" ->
            SortChanged ByName

        "updated" ->
            SortChanged ByUpdated

        _ ->
            SortChanged ByDownloads


scoreGradeClass : String -> String
scoreGradeClass grade =
    if String.startsWith "A" grade then
        "score-pill-a"

    else if String.startsWith "B" grade then
        "score-pill-b"

    else if String.startsWith "C" grade then
        "score-pill-c"

    else
        "score-pill-d"


formatScoreTenths : Int -> String
formatScoreTenths tenths =
    let
        whole =
            tenths // 10

        frac =
            modBy 10 tenths
    in
    if frac == 0 then
        String.fromInt whole

    else
        String.fromInt whole ++ "." ++ String.fromInt frac


scorePillSummary : Int -> Int -> String -> Html msg
scorePillSummary score scoreTenths grade =
    if score <= 0 || String.isEmpty grade then
        text ""

    else
        span
            [ class ("score-pill " ++ scoreGradeClass grade)
            , title ("Verification-first quality score: " ++ formatScoreTenths scoreTenths ++ "/100 (Grade " ++ grade ++ ")")
            ]
            [ text (grade ++ " · " ++ formatScoreTenths scoreTenths) ]


scoreDimRow : String -> ScoreDimension -> Html msg
scoreDimRow label dim =
    let
        pct =
            if dim.max <= 0 then
                0

            else
                Basics.min 100 ((dim.score * 100) // dim.max)

        fillCls =
            if pct >= 80 then
                "score-dim-fill"

            else if pct >= 45 then
                "score-dim-fill score-dim-fill-mid"

            else
                "score-dim-fill score-dim-fill-low"
    in
    div [ class "score-dim-row" ]
        [ div [ class "score-dim-head" ]
            [ span [] [ text label ]
            , span [ class "mono" ] [ text (String.fromInt dim.score ++ "/" ++ String.fromInt dim.max) ]
            ]
        , div [ class "score-dim-track" ]
            [ div [ class fillCls, style "width" (String.fromInt pct ++ "%") ] [] ]
        , div [ class "score-dim-summary" ] [ text dim.summary ]
        ]


scoreBreakdownSideCard : SeedScoreData -> Html msg
scoreBreakdownSideCard sc =
    div [ class "side-card" ]
        [ h3 [ class "side-title" ] [ text "Quality Score" ]
        , div [ class "score-card-top" ]
            [ div [ class "score-card-total" ]
                [ text (formatScoreTenths sc.scoreTenths)
                , Html.node "small" [] [ text ("/" ++ String.fromInt sc.max_score) ]
                ]
            , span [ class ("score-pill " ++ scoreGradeClass sc.grade) ] [ text ("Grade " ++ sc.grade) ]
            ]
        , scoreDimRow "Verification" sc.dimensions.verification
        , scoreDimRow "Audit & Closure" sc.dimensions.audit
        , scoreDimRow "Rigor & Benchmarks" sc.dimensions.rigor
        , scoreDimRow "Ecosystem" sc.dimensions.ecosystem
        ]


speedPillSummary : SeedSummary -> Html msg
speedPillSummary s =
    case s.best_speedup_x of
        Just sx ->
            let
                cls =
                    if sx >= 1.0 then
                        "proof-inline proof-ok"

                    else
                        "proof-inline proof-warn"

                baseSuffix =
                    case s.best_baseline_name of
                        Just b ->
                            if String.isEmpty b then
                                ""

                            else
                                " vs " ++ b

                        Nothing ->
                            ""
            in
            span
                [ class cls
                , title ("Hardware-tagged head-to-head benchmark: " ++ format2 sx ++ "×" ++ baseSuffix)
                ]
                [ text ("⚡ " ++ format2 sx ++ "×" ++ baseSuffix) ]

        Nothing ->
            text ""


homeSpeedRow : BenchmarkLeaderboardItem -> Html Msg
homeSpeedRow item =
    tr []
        [ td []
            [ a [ class "pkg-name", href (routeToHash (SeedDetail item.seed_name)), onClick (NavigateTo (SeedDetail item.seed_name)) ]
                [ text item.seed_name ]
            , span [ class "pkg-ver", style "margin-left" "0.4rem" ] [ text ("v" ++ item.seed_version) ]
            ]
        , td [ class "mono" ] [ text item.function ]
        , td [ class "mono" ]
            [ text
                (formatLatency item.ns_per_op
                    ++ (case item.throughput_mb_s of
                            Just mb ->
                                " · " ++ formatThroughput mb

                            Nothing ->
                                ""
                       )
                )
            ]
        , td []
            [ case item.speedup_x of
                Just sx ->
                    span
                        [ class
                            (if sx >= 1.0 then
                                "proof-inline proof-ok"

                             else
                                "proof-inline proof-warn"
                            )
                        ]
                        [ text
                            ("⚡ "
                                ++ format2 sx
                                ++ "×"
                                ++ (if String.isEmpty item.baseline_name then
                                        ""

                                    else
                                        " vs " ++ item.baseline_name
                                   )
                            )
                        ]

                Nothing ->
                    span [ class "muted-cell" ] [ text "—" ]
            ]
        ]


benchmarksLeaderboardView : Data -> Html Msg
benchmarksLeaderboardView model =
    div [ class "container dir-page" ]
        [ div [ class "dir-header" ]
            [ div []
                [ h1 [ class "dir-title" ] [ text "⚡ Speed Benchmarks — Formally Verified Rattle vs Rust & C" ]
                , p [ class "dir-sub" ]
                    [ text "Every benchmark is hardware-tagged (CPU, arch, compiler SHA-256) and compared head-to-head against native -O3 Rust/C baselines with anti-DCE black_box wrapping. Proved bounds-check elimination + zero runtime panics let Rattle match or beat unverified native code." ]
                ]
            ]
        , case model.leaderboard of
            Nothing ->
                div [ class "state-box" ] [ text "Loading hardware-tagged benchmark leaderboard…" ]

            Just lb ->
                let
                    q =
                        String.toLower (String.trim model.benchQuery)

                    filtered =
                        lb.entries
                            |> List.filter
                                (\item ->
                                    (not model.benchH2hOnly || item.speedup_x /= Nothing)
                                        && (String.isEmpty q
                                                || String.contains q (String.toLower item.seed_name)
                                                || String.contains q (String.toLower item.function)
                                                || String.contains q (String.toLower item.baseline_name)
                                                || String.contains q (String.toLower item.description)
                                           )
                                )
                in
                div []
                    [ div [ class "hero-stats", style "margin-bottom" "1.25rem", style "grid-template-columns" "repeat(4, minmax(0, 1fr))" ]
                        [ heroStat (String.fromInt lb.benchmarked_seeds) "Benchmarked Seeds" "hardware-tagged runs"
                        , heroStat (String.fromInt lb.head_to_head_seeds) "Head-to-Head vs Rust/C" "identical workload comparisons"
                        , heroStat (String.fromInt lb.faster_or_par_seeds) "Faster / On-Par (≥1.0×)" "beating or matching -O3 native"
                        , heroStat (String.fromInt lb.total_runs) "Total Runs Logged" "across CPUs & versions"
                        ]
                    , div [ class "panel", style "padding" "1rem 1.25rem", style "margin-bottom" "1.25rem" ]
                        [ div [ style "display" "flex", style "flex-wrap" "wrap", style "gap" "1rem", style "align-items" "center", style "justify-content" "space-between" ]
                            [ input
                                [ class "topbar-search-input"
                                , style "max-width" "360px"
                                , style "background" "#fff"
                                , style "color" "#111827"
                                , style "border" "1px solid #d1d5db"
                                , type_ "search"
                                , placeholder "Filter by seed, function, or baseline (e.g. lz4, sha256, serde_json)…"
                                , value model.benchQuery
                                , onInput BenchQueryChanged
                                ]
                                []
                            , label [ class "check-row", style "margin" "0" ]
                                [ input [ type_ "checkbox", checked model.benchH2hOnly, onClick ToggleBenchH2hOnly ] []
                                , span [] [ text "Head-to-head vs Rust/C only" ]
                                ]
                            , span [ class "muted-cell" ]
                                [ text ("Showing " ++ String.fromInt (List.length filtered) ++ " of " ++ String.fromInt lb.benchmarked_seeds ++ " benchmarked seeds") ]
                            ]
                        ]
                    , div [ class "dir-panel" ]
                        [ div [ class "table-wrap" ]
                            [ table [ class "data-table" ]
                                [ thead []
                                    [ tr []
                                        [ th [] [ text "Seed & Proof Tier" ]
                                        , th [] [ text "Peak Function" ]
                                        , th [] [ text "Rattle" ]
                                        , th [] [ text "Baseline" ]
                                        , th [] [ text "Speedup vs External" ]
                                        , th [] [ text "Hardware" ]
                                        ]
                                    ]
                                , tbody [] (List.map leaderboardRow filtered)
                                ]
                            ]
                        ]
                    , div [ class "panel", style "padding" "1rem 1.25rem", style "margin-top" "1.25rem" ]
                        [ h3 [ class "filter-title", style "margin-bottom" "0.5rem" ] [ text "Submit your own hardware-tagged head-to-head benchmarks" ]
                        , copySnippet model.copiedCmd "maraca bench --from-json bench-results.json --publish"
                        ]
                    ]
        ]


leaderboardRow : BenchmarkLeaderboardItem -> Html Msg
leaderboardRow item =
    let
        ( tierCls, tierLabel, tierTip ) =
            tierInlineMeta item.proved item.proof_tier item.proof_tier_label
    in
    tr []
        [ td []
            [ div [ style "display" "flex", style "flex-wrap" "wrap", style "align-items" "center", style "gap" "0.4rem" ]
                [ a [ class "pkg-name", href (routeToHash (SeedDetail item.seed_name)), onClick (NavigateTo (SeedDetail item.seed_name)) ]
                    [ text item.seed_name ]
                , span [ class "pkg-ver" ] [ text ("v" ++ item.seed_version) ]
                , span [ class tierCls, title tierTip ] [ text tierLabel ]
                ]
            , if item.benchmarked_fns > 1 then
                div [ class "muted-cell", style "font-size" "0.78rem", style "margin-top" "0.2rem" ]
                    [ text (String.fromInt item.benchmarked_fns ++ " pub fns benchmarked") ]

              else
                text ""
            ]
        , td [ class "mono" ]
            [ div [] [ text item.function ]
            , if String.isEmpty item.label then
                text ""

              else
                div [ class "muted-cell", style "font-size" "0.78rem" ] [ text item.label ]
            ]
        , td [ class "mono", style "white-space" "nowrap" ]
            [ div [] [ text (formatLatency item.ns_per_op) ]
            , case item.throughput_mb_s of
                Just mb ->
                    div [ class "muted-cell", style "font-size" "0.78rem" ] [ text (formatThroughput mb) ]

                Nothing ->
                    text ""
            ]
        , td [ class "mono", style "white-space" "nowrap" ]
            [ case item.baseline_ns_per_op of
                Just bns ->
                    text (formatLatency bns)

                Nothing ->
                    span [ class "muted-cell" ] [ text "—" ]
            ]
        , td []
            [ case item.speedup_x of
                Just sx ->
                    span
                        [ class
                            (if sx >= 1.0 then
                                "proof-inline proof-ok"

                             else
                                "proof-inline proof-warn"
                            )
                        ]
                        [ text
                            ("⚡ "
                                ++ format2 sx
                                ++ "×"
                                ++ (if String.isEmpty item.baseline_name then
                                        ""

                                    else
                                        " vs " ++ item.baseline_name
                                   )
                            )
                        ]

                Nothing ->
                    span [ class "muted-cell" ]
                        [ text (if String.isEmpty item.baseline_name then "Rattle latency only" else item.baseline_name) ]
            ]
        , td [ class "muted-cell", style "font-size" "0.82rem" ]
            [ text (item.hardware_cpu ++ (if String.isEmpty item.hardware_arch then "" else " · " ++ item.hardware_arch)) ]
        ]



-- DETAIL VIEW (PyPI Banner + crates.io Tabbed Layout)


detailView : Data -> SeedDetailData -> Html Msg
detailView model d =
    let
        latest =
            List.head (List.reverse d.versions)

        isRoot =
            d.kind == "root"

        cmd =
            installCmdFor d.kind d.name

        depsCount =
            latest |> Maybe.map (\v -> List.length v.dependencies) |> Maybe.withDefault 0
    in
    div []
        [ section [ class "pkg-banner" ]
            [ div [ class "pkg-banner-inner" ]
                [ div [ class "pkg-banner-left" ]
                    [ div [ class "breadcrumb" ]
                        [ a [ href "/", onClick (NavigateTo Home) ] [ text "maraca.dev" ]
                        , span [] [ text " / " ]
                        , a
                            [ href
                                (if isRoot then
                                    "#/roots"
                                 else if d.kind == "bin" then
                                    "#/programs"
                                 else
                                    "#/seeds"
                                )
                            , onClick
                                (NavigateTo
                                    (if isRoot then
                                        Roots
                                     else if d.kind == "bin" then
                                        Programs
                                     else
                                        SeedsList
                                    )
                                )
                            ]
                            [ text
                                (if isRoot then
                                    "AnTT Roots"
                                 else if d.kind == "bin" then
                                    "Programs"
                                 else
                                    "Seeds"
                                )
                            ]
                        , span [] [ text (" / " ++ d.name) ]
                        ]
                    , div [ class "pkg-banner-title-row" ]
                        [ h1 [ class "pkg-banner-name" ] [ text d.name ]
                        , span [ class "pkg-banner-ver" ] [ text d.latest_version ]
                        , kindPill d.kind
                        , if List.length d.versions >= 2 then
                            let
                                versionsNewest =
                                    List.reverse d.versions

                                prevV =
                                    List.drop 1 versionsNewest |> List.head

                                latestV =
                                    List.head versionsNewest

                                diffLabel =
                                    case ( prevV, latestV ) of
                                        ( Just p, Just l ) ->
                                            "Diff v" ++ p.version ++ " → v" ++ l.version

                                        _ ->
                                            ""
                            in
                            button
                                [ class "banner-diff-btn"
                                , type_ "button"
                                , title "Compare the two most recent versions"
                                , onClick
                                    (case ( prevV, latestV ) of
                                        ( Just p, Just l ) ->
                                            RunVersionDiff d.name p.version l.version

                                        _ ->
                                            NoOp
                                    )
                                ]
                                [ text diffLabel ]

                          else
                            text ""
                        , case latest of
                            Just lv ->
                                let
                                    ( bCls, bLabel ) =
                                        bannerTierMeta lv.verification.proved lv.verification.proof_tier lv.verification.proof_tier_label

                                    closureSuffix =
                                        if d.closure.verified_together && List.length d.closure.checked_packages > 1 then
                                            " · " ++ String.fromInt (List.length d.closure.checked_packages) ++ " pkgs"

                                        else
                                            ""

                                    axSuffix =
                                        if d.closure.transitive_axioms == 0 then
                                            ""

                                        else
                                            " · " ++ String.fromInt d.closure.transitive_axioms ++ " axioms"
                                in
                                span [ class bCls ] [ text (bLabel ++ closureSuffix ++ axSuffix) ]

                            Nothing ->
                                span [ class "banner-proof-badge banner-proof-warn" ] [ text "No Versions" ]
                        , case d.score of
                            Just sc ->
                                span
                                    [ class ("score-pill " ++ scoreGradeClass sc.grade)
                                    , title ("Deterministic verification-first quality score: " ++ formatScoreTenths sc.scoreTenths ++ "/100 (" ++ sc.grade ++ ")")
                                    ]
                                    [ text ("Score " ++ sc.grade ++ " · " ++ formatScoreTenths sc.scoreTenths ++ "/100") ]

                            Nothing ->
                                text ""
                        ]
                    , p [ class "pkg-banner-desc" ] [ text d.description ]
                    ]
                , div [ class "pkg-banner-right" ]
                    [ copySnippet model.copiedCmd cmd ]
                ]
            ]
        , mirrorClaimBanner model d
        , advisoryBanner model.seedAdvisories
        , div [ class "tabs-bar" ]
            [ div [ class "tabs-inner" ]
                [ tabBtn model.detailTab TabReadme "Readme"
                , tabBtn model.detailTab TabCertificate "Proofs & Verification"
                , tabBtn model.detailTab TabBenchmarks ("Benchmarks (" ++ String.fromInt (List.length model.seedBenchmarks) ++ ")")
                , tabBtn model.detailTab TabDeps ("Dependencies (" ++ String.fromInt depsCount ++ ")")
                , tabBtn model.detailTab TabVersions ("Versions (" ++ String.fromInt (List.length d.versions) ++ ")")
                ]
            ]
        , div [ class "container detail-body" ]
            [ div [ class "detail-main" ]
                [ case model.detailTab of
                    TabReadme ->
                        div []
                            [ case latest of
                                Just v ->
                                    compactCertStrip isRoot d.closure v

                                Nothing ->
                                    text ""
                            , case model.seedInterface of
                                Just iface ->
                                    if iface.name == d.name then
                                        provenSummaryCard iface

                                    else
                                        text ""

                                Nothing ->
                                    text ""
                            , case model.seedBenchmarks of
                                firstRun :: _ ->
                                    benchHighlightStrip firstRun

                                [] ->
                                    text ""
                            , if String.isEmpty (String.trim d.readme) then
                                text ""

                              else
                                div [ class "panel readme-panel" ]
                                    [ div [ class "readme-body" ] (renderMarkdown d.readme) ]
                            ]

                    TabCertificate ->
                        case latest of
                            Just v ->
                                fullCertificatePanel isRoot d.closure v model.seedInterface

                            Nothing ->
                                div [ class "state-box" ] [ text "No verification certificate available." ]

                    TabBenchmarks ->
                        benchmarksPanel model.copiedCmd d model.seedBenchmarks

                    TabDeps ->
                        dependenciesPanel d latest

                    TabVersions ->
                        versionsPanel model d
                ]
            , aside [ class "detail-sidebar" ]
                [ div [ class "side-card" ]
                    [ h3 [ class "side-title" ] [ text "Install" ]
                    , if d.kind == "bin" then
                        div []
                            [ p [ class "side-note" ] [ text "Install this Rattle executable globally to ~/.local/bin:" ]
                            , copySnippet model.copiedCmd cmd
                            ]

                      else
                        div []
                            [ p [ class "side-note" ] [ text "Run the following maraca command in your project directory:" ]
                            , copySnippet model.copiedCmd cmd
                            , p [ class "side-note" ] [ text "Or add the following line to your maraca.toml:" ]
                            , pre [ class "toml-box" ]
                                [ text (d.name ++ " = \"" ++ d.latest_version ++ "\"") ]
                            , p [ class "side-note" ] [ text "Or via cargo-rattle (live RFC 0000 index):" ]
                            , copySnippet model.copiedCmd
                                ("cargo-rattle add " ++ d.name ++ " --index https://maraca.dev/rattle-index/")
                            , p [ class "side-note" ] [ text "Or via Bazel Bzlmod (live BCR — add common --registry=https://maraca.dev/bcr to .bazelrc):" ]
                            , copySnippet model.copiedCmd
                                ("bazel_dep(name = \"" ++ d.name ++ "\", version = \"" ++ d.latest_version ++ "\")")
                            , p [ class "side-note", style "margin-top" "0.6rem" ]
                                [ a
                                    [ class "side-builder-link"
                                    , href (builderShareHash [ d.name ])
                                    , onClick (NavigateTo (BuilderRoute [ d.name ]))
                                    ]
                                    [ text "+ Open in Stack Builder ↗" ]
                                ]
                            ]

                    ]
                , case d.score of
                    Just sc ->
                        scoreBreakdownSideCard sc

                    Nothing ->
                        case model.seedScore of
                            Just sc ->
                                if sc.seed == d.name then
                                    scoreBreakdownSideCard sc

                                else
                                    text ""

                            Nothing ->
                                text ""
                , div [ class "side-card" ]
                    [ h3 [ class "side-title" ] [ text "README Badges" ]
                    , p [ class "side-note" ] [ text "Embed live proof, quality score, download, and Couplet badges in your README:" ]
                    , div [ class "badge-preview", style "display" "flex", style "flex-wrap" "wrap", style "gap" "6px" ]
                        [ img
                            [ src ("/badge/" ++ d.name ++ ".svg")
                            , alt ("maraca.dev proof tier for " ++ d.name)
                            ]
                            []
                        , img
                            [ src ("/badge/" ++ d.name ++ ".svg?metric=score")
                            , alt ("maraca.dev quality score for " ++ d.name)
                            ]
                            []
                        , img
                            [ src ("/badge/" ++ d.name ++ ".svg?metric=downloads")
                            , alt ("maraca.dev downloads for " ++ d.name)
                            ]
                            []
                        , img
                            [ src ("/badge/" ++ d.name ++ ".svg?metric=couplet")
                            , alt ("Couplet uniqueness for " ++ d.name)
                            ]
                            []
                        , img
                            [ src ("/badge/" ++ d.name ++ ".svg?metric=capabilities")
                            , alt "Capabilities badge"
                            ]
                            []
                        ]
                    , copySnippet model.copiedCmd
                        ("[![maraca proof](https://maraca.dev/badge/"
                            ++ d.name
                            ++ ".svg)](https://maraca.dev/seeds/"
                            ++ d.name
                            ++ ") [![maraca score](https://maraca.dev/badge/"
                            ++ d.name
                            ++ ".svg?metric=score)](https://maraca.dev/seeds/"
                            ++ d.name
                            ++ ") [![maraca downloads](https://maraca.dev/badge/"
                            ++ d.name
                            ++ ".svg?metric=downloads)](https://maraca.dev/seeds/"
                            ++ d.name
                            ++ ")"
                        )
                    , p [ class "side-note" ] [ text "Or add a Built with maraca badge:" ]
                    , copySnippet model.copiedCmd
                        "[![Built with maraca](https://img.shields.io/badge/built%20with-maraca-f5b82e)](https://github.com/apenugon/maraca)"
                    ]
                , div [ class "side-card" ]
                    [ h3 [ class "side-title" ] [ text "Metadata" ]
                    , dl [ class "meta-dl" ]
                        [ metaRow "Version" d.latest_version
                        , metaRow "Owner" ("@" ++ d.owner)
                        , metaRow "Kind" (if isRoot then "AnTT Root (proof library)" else "Rattle Seed (" ++ d.kind ++ ")")
                        , metaRow "License" d.license
                        , metaRow "Downloads" (formatCount d.downloads)
                        , case latest of
                            Just v ->
                                metaRow "Archive Size" (formatBytes v.size_bytes)

                            Nothing ->
                                text ""
                        , case latest of
                            Just v ->
                                metaRow "Verified" (shortTimestamp v.verification.verified_at)

                            Nothing ->
                                text ""
                        ]
                    , div [ class "side-actions" ]
                        [ a
                            [ class "btn-primary-full"
                            , href ("/api/v1/seeds/" ++ d.name ++ "/" ++ d.latest_version ++ "/download")
                            , target "_blank"
                            ]
                            [ text ("Download " ++ d.name ++ "-" ++ d.latest_version ++ ".tar.gz") ]
                        , if String.isEmpty d.repository then
                            text ""

                          else
                            a [ class "btn-secondary-full", href d.repository, target "_blank" ]
                                [ text "Repository ↗" ]
                        , a
                            [ class "btn-secondary-full"
                            , href ("/api/v1/seeds/" ++ d.name ++ "/versions/" ++ d.latest_version ++ "/contracts")
                            , target "_blank"
                            , title ("Machine-readable Contracts Document (maraca-contracts-v1) for " ++ d.name ++ " v" ++ d.latest_version)
                            ]
                            [ text "Contracts JSON" ]
                        , a
                            [ class "btn-secondary-full"
                            , href ("/api/v1/seeds/" ++ d.name ++ "/versions/" ++ d.latest_version ++ "/capabilities")
                            , target "_blank"
                            , title ("Machine-readable Capabilities Document (maraca-capabilities-v1) for " ++ d.name ++ " v" ++ d.latest_version)
                            ]
                            [ text "Capabilities JSON" ]
                        , if List.length d.versions >= 2 then
                            a
                                [ class "btn-secondary-full"
                                , href ("/api/v1/seeds/" ++ d.name ++ "/diff")
                                , target "_blank"
                                , rel "noopener"
                                , title ("Machine-readable version diff for " ++ d.name ++ " (all versions)")
                                ]
                                [ text "Diff JSON" ]

                          else
                            text ""
                        , a [ class "btn-secondary-full", href ("/api/v1/seeds/" ++ d.name ++ "/interface"), target "_blank" ]
                            [ text "Formal Interface JSON" ]
                        ]
                    ]
                , div [ class "side-card" ]
                    [ h3 [ class "side-title" ] [ text ("Used By (" ++ String.fromInt (List.length d.reverse_dependencies) ++ ")") ]
                    , if List.isEmpty d.reverse_dependencies then
                        p [ class "side-note" ] [ text "No published dependents yet." ]

                      else
                        ul [ class "side-dep-list" ]
                            (List.map
                                (\n ->
                                    li []
                                        [ a [ class "side-dep-link", href (routeToHash (SeedDetail n)), onClick (NavigateTo (SeedDetail n)) ]
                                            [ text n ]
                                        ]
                                )
                                d.reverse_dependencies
                            )
                    ]
                ]
            ]
        ]


mirroredGitHubSlug : SeedDetailData -> Maybe String
mirroredGitHubSlug d =
    let
        trimmed =
            String.trim d.repository

        cleaned =
            if String.endsWith ".git" trimmed then
                String.dropRight 4 trimmed

            else if String.endsWith "/" trimmed then
                String.dropRight 1 trimmed

            else
                trimmed
    in
    if d.owner == "maraca-official" && String.startsWith "https://github.com/" cleaned && not (String.startsWith "https://github.com/apenugon/" cleaned) then
        let
            slug =
                String.dropLeft (String.length "https://github.com/") cleaned
        in
        if String.contains "/" slug then
            Just slug

        else
            Nothing

    else
        Nothing


mirrorClaimBanner : Data -> SeedDetailData -> Html Msg
mirrorClaimBanner model d =
    case mirroredGitHubSlug d of
        Nothing ->
            text ""

        Just slug ->
            let
                issueUrl =
                    "https://github.com/apenugon/maraca-registry/issues/new?title="
                        ++ Url.percentEncode ("[Claim / Removal] " ++ d.name ++ " (" ++ slug ++ ")")
                        ++ "&body="
                        ++ Url.percentEncode ("Upstream repository: https://github.com/" ++ slug ++ "\nSeed on maraca.dev: https://maraca.dev/#/seeds/" ++ d.name ++ "\n\nRequest (claim ownership / transfer to maraca.dev username / remove mirror):")
            in
            div [ class "mirror-banner-wrap" ]
                [ div [ class "container" ]
                    [ div [ class "mirror-banner-row" ]
                        [ div [ class "mirror-banner-left" ]
                            [ span [ class "mirror-pill" ] [ text "GitHub Mirror" ]
                            , span []
                                [ text "Indexed & sandbox-verified from "
                                , a [ href d.repository, target "_blank", class "inline-link" ] [ text slug ]
                                , text " with unmodified proofs — not submitted by its author."
                                ]
                            ]
                        , button [ class "mirror-claim-btn", type_ "button", onClick ToggleClaimPanel ]
                            [ text
                                (if model.showClaimPanel then
                                    "Hide claim options"

                                 else
                                    "Author? Claim or remove"
                                )
                            ]
                        ]
                    , if model.showClaimPanel then
                        div [ class "mirror-claim-panel" ]
                            [ div [ class "mirror-claim-grid" ]
                                [ div [ class "mirror-claim-card" ]
                                    [ h4 [] [ text "1. Instant cryptographic claim via GitHub Actions OIDC" ]
                                    , p []
                                        [ text "No login, API token, or admin approval needed. Add "
                                        , code [] [ text "apenugon/setup-maraca@v1" ]
                                        , text " with "
                                        , code [] [ text "id-token: write" ]
                                        , text " in "
                                        , code [] [ text slug ]
                                        , text " (or run "
                                        , code [] [ text "maraca init --ci && maraca publish --oidc" ]
                                        , text "). maraca.dev verifies GitHub's RS256 OIDC signature, transfers ownership to your repo automatically, and logs it in the signed transparency log."
                                        ]
                                    , copySnippet model.copiedCmd "uses: apenugon/setup-maraca@v1  # with: run-publish-oidc: true"
                                    , div [ style "margin-top" "8px" ]
                                        [ copySnippet model.copiedCmd "maraca init --ci && maraca publish --oidc" ]
                                    ]
                                , div [ class "mirror-claim-card" ]
                                    [ h4 [] [ text "2. Transfer to an account or request removal" ]
                                    , p []
                                        [ text "Prefer to manage "
                                        , code [] [ text d.name ]
                                        , text " under a maraca.dev user account, or want this mirror taken down immediately? Open a 1-click request from your GitHub account."
                                        ]
                                    , a [ class "btn-secondary-full", href issueUrl, target "_blank" ]
                                        [ text "Open claim / removal request on GitHub ↗" ]
                                    ]
                                ]
                            ]

                      else
                        text ""
                    ]
                ]


tabBtn : DetailTab -> DetailTab -> String -> Html Msg
tabBtn active target label =
    button
        [ class ("tab-btn" ++ (if active == target then " tab-btn-active" else ""))
        , type_ "button"
        , onClick (SelectDetailTab target)
        ]
        [ text label ]


metaRow : String -> String -> Html msg
metaRow k v =
    div [ class "meta-dl-row" ]
        [ dt [] [ text k ]
        , dd [] [ text v ]
        ]


compactCertStrip : Bool -> ClosureVerification -> SeedVersion -> Html Msg
compactCertStrip isRoot closure v =
    let
        ver =
            v.verification

        pkgCount =
            List.length closure.checked_packages

        ( tierCls, tierShort, tierTip ) =
            tierInlineMeta ver.proved ver.proof_tier ver.proof_tier_label
    in
    div [ class (if ver.proved then "cert-strip" else "cert-strip cert-strip-warn") ]
        [ div [ class "cert-strip-items" ]
            [ span [ class tierCls, title tierTip ] [ text tierShort ]
            , if ver.proved && closure.verified_together && pkgCount > 1 then
                span [ class "cert-strip-item" ]
                    [ strong [] [ text (String.fromInt pkgCount ++ "/" ++ String.fromInt pkgCount) ]
                    , text " pkgs same build"
                    ]

              else if ver.proved && not closure.verified_together then
                span [ class "cert-strip-warn-label" ] [ text "! Closure Incomplete" ]

              else
                text ""
            , if closure.transitive_axioms > 0 then
                span [ class "cert-strip-item" ] [ strong [] [ text (String.fromInt closure.transitive_axioms) ], text " axioms" ]

              else
                text ""
            , span [ class "cert-strip-item" ] [ strong [] [ text (String.fromInt closure.total_proof_holes) ], text " holes" ]
            , span [ class "cert-strip-item" ]
                [ strong [] [ text (String.fromInt ver.tests_passed) ]
                , text (if isRoot then " declarations" else " tests")
                ]
            , span [ class "cert-strip-item mono" ] [ text ("sha256:" ++ String.left 10 ver.compiler_sha256) ]
            ]
        , button [ class "cert-strip-link", type_ "button", onClick (SelectDetailTab TabCertificate) ]
            [ text "What was proven →" ]
        ]


proofTierBadge : ProofSummary -> Html msg
proofTierBadge ps =
    let
        ( cls, icon ) =
            case ps.proof_tier of
                "full_spec" ->
                    ( "proof-tier-pill proof-tier-functional", "★ " )

                "full_functional" ->
                    ( "proof-tier-pill proof-tier-functional", "★ " )

                "partial_spec" ->
                    ( "proof-tier-pill proof-tier-partial", "◐ " )

                "partial_functional" ->
                    ( "proof-tier-pill proof-tier-partial", "◐ " )

                "proof_root" ->
                    ( "proof-tier-pill proof-tier-root", "⊢ " )

                "total_safe" ->
                    ( "proof-tier-pill proof-tier-total", "✓ " )

                "verified_bin" ->
                    ( "proof-tier-pill proof-tier-functional", "✓ " )

                "unproved_bin" ->
                    ( "proof-tier-pill proof-tier-unproved", "⚠ " )

                _ ->
                    ( "proof-tier-pill proof-tier-io", "◈ " )
    in
    span [ class cls ] [ text (icon ++ ps.proof_tier_label) ]


provenSummaryCard : SeedInterfaceData -> Html Msg
provenSummaryCard iface =
    let
        ps =
            iface.proof_summary

        contractCount =
            List.length ps.contract_fns

        specCount =
            List.length ps.spec_theorems

        inspectLabel =
            if contractCount > 0 && specCount > 0 then
                "Inspect " ++ String.fromInt contractCount ++ " contracts & " ++ String.fromInt specCount ++ " specs →"

            else if contractCount > 0 then
                "Inspect " ++ String.fromInt contractCount ++ " proved contracts →"

            else if specCount > 0 then
                "Inspect " ++ String.fromInt specCount ++ " AnTT specs →"

            else
                "Full proofs & certificate →"
    in
    div [ class "panel proven-summary-panel" ]
        [ div [ class "proven-summary-head" ]
            [ div [ class "proven-title-group" ]
                [ h3 [ class "proven-summary-title" ] [ text "What Is Proven" ]
                , proofTierBadge ps
                ]
            , button [ class "cert-strip-link", type_ "button", onClick (SelectDetailTab TabCertificate) ]
                [ text inspectLabel ]
            ]
        , if String.isEmpty ps.proof_tier_explanation then
            text ""

          else
            p [ class "proven-tier-expl" ] [ text ps.proof_tier_explanation ]
        , ul [ class "proven-guarantees-list" ]
            (List.map
                (\g ->
                    li [ class "proven-guarantee-item" ]
                        [ span [ class "proven-check" ] [ text "✓" ]
                        , span [] [ text g ]
                        ]
                )
                ps.guarantees
            )
        , if List.isEmpty ps.not_proven && List.isEmpty ps.weak_contract_fns then
            text ""

          else
            div [ class "proven-scope-note" ]
                [ div [ class "proven-scope-label" ] [ text "Scope / Below Full Spec Compliance" ]
                , ul [ class "proven-not-list" ]
                    (List.map
                        (\n ->
                            li [ class "proven-not-item" ]
                                [ span [ class "proven-info-mark" ] [ text "ℹ" ]
                                , span [] [ text n ]
                                ]
                        )
                        ps.not_proven
                        ++ List.map
                            (\wf ->
                                li [ class "proven-not-item" ]
                                    [ span [ class "proven-info-mark" ] [ text "◐" ]
                                    , span []
                                        [ code [] [ text wf.name ]
                                        , text (" (" ++ wf.strength ++ "): " ++ wf.reason)
                                        ]
                                    ]
                            )
                            (List.take 8 ps.weak_contract_fns)
                    )
                ]
        ]


fullCertificatePanel : Bool -> ClosureVerification -> SeedVersion -> Maybe SeedInterfaceData -> Html Msg
fullCertificatePanel isRoot closure v maybeIface =
    let
        ver =
            v.verification
    in
    div []
        [ div [ class "panel cert-panel" ]
            [ div [ class "cert-panel-head" ]
                [ h2 [ class "panel-h2" ] [ text "Formal Verification Certificate" ]
                , proofInline ver
                ]
            , div [ class "closure-banner" ]
                [ strong [] [ text "Compositional Closure Guarantee: " ]
                , text
                    (if closure.verified_together then
                        "This package and every transitive dependency ("
                            ++ String.fromInt (List.length closure.checked_packages)
                            ++ " total) were machine-checked under the identical "
                            ++ (if isRoot then "AnTT prover" else "Stage-5 Rattle compiler")
                            ++ " binary with zero proof holes and zero interface skew."

                     else
                        "One or more transitive dependencies are missing, unproved, or were checked with a different compiler SHA-256."
                    )
                ]
            , div [ class "closure-pills" ]
                (List.map
                    (\pkg ->
                        a [ class "closure-pkg-pill", href (routeToHash (SeedDetail pkg)), onClick (NavigateTo (SeedDetail pkg)) ]
                            [ text ("✓ " ++ pkg) ]
                    )
                    closure.checked_packages
                )
            , div [ class "cert-kv-grid" ]
                [ certCell "Proof Tier"
                    (if String.isEmpty ver.proof_tier_label then
                        if ver.proved then "Memory & Bounds Safe" else "Compiled (Unproved)"

                     else
                        ver.proof_tier_label
                    )
                , certCell "Closure Verified Together" (if closure.verified_together then "Yes (" ++ String.fromInt (List.length closure.checked_packages) ++ " pkgs, same build)" else "No")
                , certCell "Unproved Modules" (String.fromInt ver.unproved_modules)
                , certCell "Proof Holes (Closure)" (String.fromInt closure.total_proof_holes)
                , certCell "Unsafe / Extern FFI" (String.fromInt ver.unsafe_blocks ++ " unsafe · " ++ String.fromInt ver.extern_fns ++ " extern")
                , certCell "Proof Mutation Check"
                    (if ver.mutation_tested > 0 then
                        String.fromInt ver.mutation_killed
                            ++ "/"
                            ++ String.fromInt ver.mutation_tested
                            ++ " killed"
                            ++ (if ver.mutation_survived > 0 then
                                    " (" ++ String.fromInt ver.mutation_survived ++ " survived!)"

                                else
                                    " ✓"
                               )

                     else
                        "Static + AnTT"
                    )
                , div [ class "cert-cell" ]
                    [ div [ class "cert-cell-k" ]
                        [ text "Contract Uniqueness ("
                        , a
                            [ href "https://github.com/notrabbits/rattle-couplet"
                            , target "_blank"
                            , rel "noopener"
                            , style "color" "inherit"
                            , style "text-decoration" "underline"
                            ]
                            [ text "Couplet" ]
                        , text ")"
                        ]
                    , div [ class "cert-cell-v" ]
                        [ text
                            (if ver.couplet_checked_fns == 0 then
                                "Not checked"

                             else if ver.couplet_impossible > 0 then
                                "✘ " ++ String.fromInt ver.couplet_impossible ++ " WRITER'S BLOCK (impossible)"

                             else if ver.couplet_couplets > 0 then
                                "⚠ " ++ String.fromInt ver.couplet_couplets ++ " COUPLET (loose — blocks full_spec)"

                             else if ver.couplet_draft > 0 then
                                String.fromInt ver.couplet_one_liners
                                    ++ "/"
                                    ++ String.fromInt ver.couplet_checked_fns
                                    ++ " ONE-LINER · "
                                    ++ String.fromInt ver.couplet_draft
                                    ++ " DRAFT (not settled)"

                             else if ver.couplet_one_liners > 0 then
                                String.fromInt ver.couplet_one_liners
                                    ++ "/"
                                    ++ String.fromInt ver.couplet_checked_fns
                                    ++ " ONE-LINER ✓"

                             else
                                "Not checked"
                            )
                        ]
                    ]
                , div [ class "cert-cell" ]
                    [ div [ class "cert-cell-k" ]
                        [ text "Threat-Model Audit ("
                        , a
                            [ href "https://github.com/Krshs90/rattle-guard"
                            , target "_blank"
                            , rel "noopener"
                            , style "color" "inherit"
                            , style "text-decoration" "underline"
                            ]
                            [ text "rattle-guard" ]
                        , text ")"
                        ]
                    , div [ class "cert-cell-v" ]
                        [ text
                            (if ver.rattle_guard_blocking > 0 then
                                "⚠ " ++ String.fromInt ver.rattle_guard_blocking ++ " blocking finding(s) (blocks full_spec)"

                             else if not (String.isEmpty ver.rattle_guard_version) then
                                "Clean (v" ++ ver.rattle_guard_version ++ ", 0 Trojan/blocking) ✓"

                             else
                                "Checked on next publish"
                            )
                        ]
                    ]
                , certCell "antt-core Proved Kernel" (if ver.core_kernel_verified then "Rechecked ✓" else if isRoot then "Pending" else "Rattle AnTT")
                , certCell (if isRoot then "Declarations Admitted" else "Unit Tests Passed") (String.fromInt ver.tests_passed)
                , certCell (if isRoot then "AnTT Modules" else "Spec Files") (String.fromInt ver.spec_files)
                , certCell "Proof Files" (String.fromInt ver.proof_files)
                , certCell "Verified At" (shortTimestamp ver.verified_at)
                ]
            , div [ class "cert-hashes" ]
                [ div [ class "hash-row" ]
                    [ span [ class "hash-k" ] [ text (if isRoot then "AnTT Prover SHA-256" else "Rattle Compiler SHA-256") ]
                    , code [ class "hash-v" ] [ text ver.compiler_sha256 ]
                    ]
                , div [ class "hash-row" ]
                    [ span [ class "hash-k" ] [ text "Tarball SHA-256" ]
                    , code [ class "hash-v" ] [ text v.tarball_sha256 ]
                    ]
                ]
            ]
        , case maybeIface of
            Just iface ->
                provenDetailsSection iface

            Nothing ->
                text ""
        ]


provenDetailsSection : SeedInterfaceData -> Html msg
provenDetailsSection iface =
    let
        ps =
            iface.proof_summary
    in
    div []
        [ div [ class "panel cert-panel" ]
            [ div [ class "proven-summary-head" ]
                [ h2 [ class "panel-h2", style "margin" "0" ] [ text "What Exactly Was Proven" ]
                , proofTierBadge ps
                ]
            , if String.isEmpty ps.proof_tier_explanation then
                text ""

              else
                p [ class "proven-tier-expl" ] [ text ps.proof_tier_explanation ]
            , ul [ class "proven-guarantees-list" ]
                (List.map
                    (\g ->
                        li [ class "proven-guarantee-item" ]
                            [ span [ class "proven-check" ] [ text "✓" ]
                            , span [] [ text g ]
                            ]
                    )
                    ps.guarantees
                )
            , if List.isEmpty ps.not_proven && List.isEmpty ps.weak_contract_fns then
                text ""

              else
                div [ class "proven-scope-note" ]
                    [ div [ class "proven-scope-label" ] [ text "Scope / Below Full Spec Compliance" ]
                    , ul [ class "proven-not-list" ]
                        (List.map
                            (\n ->
                                li [ class "proven-not-item" ]
                                    [ span [ class "proven-info-mark" ] [ text "ℹ" ]
                                    , span [] [ text n ]
                                    ]
                            )
                            ps.not_proven
                            ++ List.map
                                (\wf ->
                                    li [ class "proven-not-item" ]
                                        [ span [ class "proven-info-mark" ] [ text "◐" ]
                                        , span []
                                            [ code [] [ text wf.name ]
                                            , text (" [" ++ wf.file ++ ", " ++ wf.strength ++ "]: " ++ wf.reason)
                                            ]
                                        ]
                                )
                                ps.weak_contract_fns
                        )
                    ]
            ]
        , if List.isEmpty ps.contract_fns then
            text ""

          else
            div [ class "panel cert-panel" ]
                [ h2 [ class "panel-h2" ]
                    [ text ("Proved Public Contracts (" ++ String.fromInt (List.length ps.contract_fns) ++ ")") ]
                , p [ class "side-note" ]
                    [ text "Every requires / ensures clause below was statically discharged by AnTT during sandboxed verification:" ]
                , div [ class "proven-items-stack" ]
                    (List.map
                        (\item ->
                            div [ class "proven-code-card" ]
                                [ div [ class "proven-code-file" ] [ text item.file ]
                                , pre [ class "proven-code-pre" ] [ code [] [ text item.declaration ] ]
                                ]
                        )
                        ps.contract_fns
                    )
                ]
        , if List.isEmpty ps.spec_theorems then
            text ""

          else
            div [ class "panel cert-panel" ]
                [ h2 [ class "panel-h2" ]
                    [ text ("AnTT Specifications & Theorems (" ++ String.fromInt (List.length ps.spec_theorems) ++ ")") ]
                , p [ class "side-note" ]
                    [ text "Machine-checked AnTT definitions and theorems shipped in specs/*.antt:" ]
                , div [ class "proven-items-stack" ]
                    (List.map
                        (\item ->
                            div [ class "proven-code-card" ]
                                [ div [ class "proven-code-file" ] [ text item.file ]
                                , pre [ class "proven-code-pre" ] [ code [] [ text item.declaration ] ]
                                ]
                        )
                        ps.spec_theorems
                    )
                ]
        ]


certCell : String -> String -> Html msg
certCell k v =
    div [ class "cert-cell" ]
        [ div [ class "cert-cell-k" ] [ text k ]
        , div [ class "cert-cell-v" ] [ text v ]
        ]


dependenciesPanel : SeedDetailData -> Maybe SeedVersion -> Html Msg
dependenciesPanel d latest =
    let
        deps =
            latest |> Maybe.map .dependencies |> Maybe.withDefault []
    in
    div [ class "panel" ]
        [ h2 [ class "panel-h2" ] [ text ("Direct Dependencies (" ++ String.fromInt (List.length deps) ++ ")") ]
        , if List.isEmpty deps then
            p [ class "muted-p" ] [ text "This package has zero external dependencies." ]

          else
            div [ class "dep-table" ]
                (List.map
                    (\dep ->
                        div [ class "dep-table-row" ]
                            [ a [ class "pkg-name", href (routeToHash (SeedDetail dep.name)), onClick (NavigateTo (SeedDetail dep.name)) ]
                                [ text dep.name ]
                            , span [ class "pkg-ver" ] [ text dep.version_req ]
                            ]
                    )
                    deps
                )
        , h2 [ class "panel-h2 panel-h2-spaced" ]
            [ text ("Dependents (" ++ String.fromInt (List.length d.reverse_dependencies) ++ ")") ]
        , if List.isEmpty d.reverse_dependencies then
            p [ class "muted-p" ] [ text "No published packages depend on this yet." ]

          else
            div [ class "dep-table" ]
                (List.map
                    (\rev ->
                        div [ class "dep-table-row" ]
                            [ a [ class "pkg-name", href (routeToHash (SeedDetail rev)), onClick (NavigateTo (SeedDetail rev)) ]
                                [ text rev ]
                            ]
                    )
                    d.reverse_dependencies
                )
        ]


benchHighlightStrip : BenchmarkRun -> Html Msg
benchHighlightStrip run =
    let
        preview =
            run.entries
                |> List.take 3
                |> List.map
                    (\e ->
                        let
                            sp =
                                case e.speedup_x of
                                    Just x ->
                                        if not (String.isEmpty e.baseline_name) then
                                            " (" ++ formatSpeedup x ++ " vs " ++ e.baseline_name ++ ")"

                                        else
                                            " (" ++ formatSpeedup x ++ ")"

                                    Nothing ->
                                        ""
                        in
                        span [ class "bench-pill" ]
                            [ code [] [ text e.function ]
                            , text (": " ++ formatLatency e.ns_per_op ++ sp)
                            ]
                    )
    in
    div [ class "bench-strip" ]
        [ div [ class "bench-strip-left" ]
            [ span [ class "bench-strip-title" ] [ text "⚡ Performance" ]
            , span [ class "bench-strip-hw" ] [ text (run.hardware_cpu ++ " · " ++ run.hardware_arch) ]
            , div [ class "bench-strip-pills" ] preview
            ]
        , button [ class "cert-strip-link", type_ "button", onClick (SelectDetailTab TabBenchmarks) ]
            [ text "All benchmarks →" ]
        ]


benchmarksPanel : Maybe String -> SeedDetailData -> List BenchmarkRun -> Html Msg
benchmarksPanel copiedCmd d runs =
    let
        submitCmd =
            "maraca bench --seed " ++ d.name ++ " --fn <function> --ns <ns_per_op> --publish"
    in
    div [ class "bench-stack" ]
        ((if List.isEmpty runs then
            [ div [ class "panel" ]
                [ h2 [ class "panel-h2" ] [ text "Performance Benchmarks" ]
                , p [ class "muted-p" ]
                    [ text "No hardware-tagged benchmarks have been submitted for "
                    , code [ class "md-inline-code" ] [ text d.name ]
                    , text " yet. Run "
                    , code [ class "md-inline-code" ] [ text "maraca bench --publish" ]
                    , text " with your API token to share measured call latency and throughput on your hardware."
                    ]
                ]
            ]

          else
            List.map benchmarkRunCard runs
         )
            ++ [ div [ class "panel" ]
                    [ h3 [ class "panel-h2" ] [ text "Submit Benchmarks from Your Hardware" ]
                    , p [ class "muted-p" ]
                        [ text "Authenticate once via "
                        , a [ href "/tokens", onClick (NavigateTo Account) ] [ text "API Tokens" ]
                        , text " ("
                        , code [ class "md-inline-code" ] [ text "maraca login" ]
                        , text "), then publish measured per-function latency, throughput, and baseline comparisons tagged with your CPU, architecture, OS, and compiler SHA-256:"
                        ]
                    , copySnippet copiedCmd submitCmd
                    ]
               ]
        )


benchmarkRunCard : BenchmarkRun -> Html msg
benchmarkRunCard run =
    div [ class "panel bench-run-card" ]
        [ div [ class "bench-run-head" ]
            [ div [ class "bench-hw-group" ]
                [ span [ class "bench-hw-cpu" ] [ text run.hardware_cpu ]
                , span [ class "kind-pill kind-lib" ] [ text run.hardware_arch ]
                , if run.hardware_cores > 0 then
                    span [ class "pkg-ver" ] [ text (String.fromInt run.hardware_cores ++ " cores") ]

                  else
                    text ""
                , span [ class "pkg-ver" ] [ text run.hardware_os ]
                ]
            , div [ class "bench-meta-right" ]
                [ span [ class "muted-cell" ]
                    [ text ("v" ++ run.seed_version ++ " · @" ++ run.submitted_by ++ " · " ++ shortTimestamp run.created_at) ]
                , if String.isEmpty run.compiler_sha256 then
                    text ""

                  else
                    span [ class "muted-cell mono" ] [ text ("rattle:" ++ String.left 10 run.compiler_sha256) ]
                ]
            ]
        , if String.isEmpty run.notes then
            text ""

          else
            p [ class "bench-notes" ] [ text run.notes ]
        , div [ class "table-wrap" ]
            [ table [ class "data-table" ]
                [ thead []
                    [ tr []
                        [ th [] [ text "Function" ]
                        , th [] [ text "Workload" ]
                        , th [] [ text "Latency" ]
                        , th [] [ text "Throughput" ]
                        , th [] [ text "vs Baseline" ]
                        ]
                    ]
                , tbody []
                    (List.map benchmarkEntryRow run.entries)
                ]
            ]
        ]


benchmarkEntryRow : BenchmarkEntry -> Html msg
benchmarkEntryRow e =
    tr []
        [ td [ class "mono" ] [ text e.function ]
        , td [] [ text (if String.isEmpty e.label then "—" else e.label) ]
        , td [ class "mono" ] [ text (formatLatency e.ns_per_op) ]
        , td [ class "mono" ]
            [ text
                (case e.throughput_mb_s of
                    Just mb ->
                        formatThroughput mb

                    Nothing ->
                        "—"
                )
            ]
        , td []
            [ case ( e.speedup_x, String.isEmpty e.baseline_name ) of
                ( Just x, False ) ->
                    span
                        [ class
                            (if x >= 1.0 then
                                "proof-inline proof-ok"

                             else
                                "proof-inline proof-warn"
                            )
                        ]
                        [ text (formatSpeedup x ++ " vs " ++ e.baseline_name) ]

                ( Just x, True ) ->
                    span [ class "proof-inline proof-ok" ] [ text (formatSpeedup x) ]

                _ ->
                    span [ class "muted-cell" ]
                        [ text (if String.isEmpty e.baseline_name then "—" else e.baseline_name) ]
            ]
        ]


formatLatency : Float -> String
formatLatency ns =
    if ns >= 1000000.0 then
        format2 (ns / 1000000.0) ++ " ms"

    else if ns >= 1000.0 then
        format2 (ns / 1000.0) ++ " µs"

    else
        format2 ns ++ " ns"


formatThroughput : Float -> String
formatThroughput mb =
    if mb >= 1000.0 then
        format2 (mb / 1000.0) ++ " GB/s"

    else
        format2 mb ++ " MB/s"


formatSpeedup : Float -> String
formatSpeedup x =
    if x >= 1.0 then
        format2 x ++ "× faster"

    else
        format2 x ++ "×"


format2 : Float -> String
format2 x =
    let
        scaled =
            round (x * 100.0)

        whole =
            scaled // 100

        frac =
            modBy 100 scaled

        fracStr =
            if frac < 10 then
                "0" ++ String.fromInt frac

            else
                String.fromInt frac
    in
    String.fromInt whole ++ "." ++ fracStr


diffJsonHref : String -> String -> String -> String
diffJsonHref seed fromV toV =
    "/api/v1/seeds/" ++ seed ++ "/diff?from=" ++ fromV ++ "&to=" ++ toV


diffCliCommand : String -> String -> String -> String
diffCliCommand seed fromV toV =
    "maraca diff --remote " ++ seed ++ " " ++ fromV ++ " " ++ toV


versionsPanel : Data -> SeedDetailData -> Html Msg
versionsPanel model d =
    let
        versionsList =
            List.reverse d.versions

        canDiff =
            List.length versionsList >= 2

        diffCard =
            if canDiff then
                diffPanel model.copiedCmd model.diffFrom model.diffTo model.versionDiff d versionsList

            else
                text ""
    in
    div [ class "panel" ]
        [ h2 [ class "panel-h2" ] [ text "Published Versions" ]
        , diffCard
        , div [ class "table-wrap" ]
            [ table [ class "data-table" ]
                [ thead []
                    [ tr []
                        [ th [] [ text "Version" ]
                        , th [] [ text "Published" ]
                        , th [] [ text "Size" ]
                        , th [] [ text "Proof Status" ]
                        , th [] [ text "SHA-256" ]
                        ]
                    ]
                , tbody []
                    (List.indexedMap
                        (\idx v ->
                            let
                                prevVersion =
                                    List.head (List.drop (idx + 1) versionsList)
                            in
                            tr []
                                [ td [ class "mono" ]
                                    [ text v.version
                                    , case prevVersion of
                                        Just prev ->
                                            span [ class "version-diff-link" ]
                                                [ text " "
                                                , button
                                                    [ class "vd-row-diff-btn"
                                                    , type_ "button"
                                                    , title ("Compare " ++ prev.version ++ " → " ++ v.version)
                                                    , onClick (RunVersionDiff d.name prev.version v.version)
                                                    ]
                                                    [ text "diff" ]
                                                ]

                                        Nothing ->
                                            text ""
                                    ]
                                , td [] [ text (shortTimestamp v.published_at) ]
                                , td [] [ text (formatBytes v.size_bytes) ]
                                , td [] [ proofInline v.verification ]
                                , td [ class "mono muted-cell", title v.tarball_sha256 ] [ text (shortHash v.tarball_sha256) ]
                                ]
                        )
                        versionsList
                    )
                ]
            ]
        ]


diffPanel : Maybe String -> String -> String -> VersionDiffState -> SeedDetailData -> List SeedVersion -> Html Msg
diffPanel copiedCmd fromSel toSel state d versionsList =
    let
        versionOptions selectedVal =
            List.map
                (\v ->
                    option [ value v.version, selected (v.version == selectedVal) ] [ text v.version ]
                )
                versionsList

        diffCmd =
            diffCliCommand d.name fromSel toSel

        jsonHref =
            diffJsonHref d.name fromSel toSel

        controls =
            div [ class "vd-controls" ]
                [ label [ class "vd-field" ]
                    [ span [ class "vd-field-label" ] [ text "From" ]
                    , select
                        [ class "vd-select"
                        , onInput DiffFromChanged
                        ]
                        (versionOptions fromSel)
                    ]
                , span [ class "vd-arrow" ] [ text "→" ]
                , label [ class "vd-field" ]
                    [ span [ class "vd-field-label" ] [ text "To" ]
                    , select
                        [ class "vd-select"
                        , onInput DiffToChanged
                        ]
                        (versionOptions toSel)
                    ]
                , button
                    [ class "vd-compare-btn"
                    , type_ "button"
                    , onClick (RunVersionDiff d.name fromSel toSel)
                    ]
                    [ text "Compare" ]
                , let
                    fullDiffUrl =
                        "https://maraca.dev/#" ++ seedDetailDiffHash d.name fromSel toSel

                    isCopied =
                        copiedCmd == Just fullDiffUrl
                  in
                  button
                    [ class ("vd-copy-link-btn" ++ (if isCopied then " vd-copy-link-copied" else ""))
                    , type_ "button"
                    , title "Copy deep link to this diff"
                    , onClick (CopyInstall fullDiffUrl)
                    ]
                    [ text (if isCopied then "Copied!" else "Copy Link") ]
                , a
                    [ href jsonHref
                    , target "_blank"
                    , rel "noopener"
                    , class "vd-json-link"
                    , title "Open raw JSON response"
                    ]
                    [ text "JSON ↗" ]
                ]
    in
    div [ class "vd-card" ]
        [ div [ class "vd-card-header" ]
            [ h3 [ class "vd-card-title" ] [ text "Compare Versions (Contract & Capability Diff)" ]
            , controls
            ]
        , diffResultBody copiedCmd state diffCmd
        ]


diffResultBody : Maybe String -> VersionDiffState -> String -> Html Msg
diffResultBody copiedCmd state diffCmd =
    case state of
        DiffIdle ->
            div [ class "vd-hint" ]
                [ text "Pick two versions and hit Compare — or click a row's diff link — to see capability, contract, dependency and metadata changes." ]

        DiffLoading fromV toV ->
            div [ class "vd-hint vd-hint-loading" ]
                [ text ("Comparing " ++ fromV ++ " → " ++ toV ++ "…") ]

        DiffFailed err ->
            div [ class "vd-error" ] [ text err ]

        DiffLoaded doc ->
            diffDocView copiedCmd doc diffCmd


diffDocView : Maybe String -> VersionDiffDoc -> String -> Html Msg
diffDocView copiedCmd doc diffCmd =
    let
        verdict =
            if doc.upgrade_safe then
                span [ class "vd-verdict vd-verdict-safe" ] [ text "✓ Upgrade Safe" ]

            else
                span [ class "vd-verdict vd-verdict-risk" ]
                    [ text
                        ("⚠ Upgrade Has Risks"
                            ++ (if List.isEmpty doc.risk_reasons then
                                    ""

                                else
                                    ": " ++ String.join " · " doc.risk_reasons)
                        )
                    ]
    in
    div [ class "vd-body" ]
        [ div [ class "vd-verdict-row" ]
            [ verdict
            , copySnippet copiedCmd diffCmd
            ]
        , div [ class "vd-grid" ]
            [ diffCapabilitiesColumn doc.capability_diff
            , diffContractsColumn doc.contract_diff
            , diffMetaDepsColumn doc.dependency_diff doc.metadata_diff
            ]
        ]


diffDeltaChip : String -> Int -> Html msg
diffDeltaChip label delta =
    span
        [ class
            ("vd-delta "
                ++ (if delta > 0 then
                        "vd-delta-up"

                    else if delta < 0 then
                        "vd-delta-down"

                    else
                        "vd-delta-zero"
                   )
            )
        ]
        [ text
            (label
                ++ " "
                ++ (if delta > 0 then
                        "+" ++ String.fromInt delta

                    else
                        String.fromInt delta)
            )
        ]


diffFnList : List String -> String -> Html msg
diffFnList fns emptyLabel =
    if List.isEmpty fns then
        span [ class "vd-none" ] [ text emptyLabel ]

    else
        ul [ class "vd-fn-list" ]
            (List.map (\f -> li [ class "mono" ] [ text f ]) fns)


diffFnChangeList : List FnContractChange -> String -> Html msg
diffFnChangeList changes emptyLabel =
    if List.isEmpty changes then
        span [ class "vd-none" ] [ text emptyLabel ]

    else
        ul [ class "vd-fn-list" ]
            (List.map
                (\c ->
                    li []
                        [ span [ class "mono vd-fn-name" ] [ text c.name ]
                        , text
                            (if List.isEmpty c.reasons then
                                ""

                             else
                                " — " ++ String.join "; " c.reasons)
                        ]
                )
                changes
            )


diffSubhead : String -> Html msg
diffSubhead label =
    div [ class "vd-subhead" ] [ text label ]


diffDlRow : String -> String -> Bool -> Html msg
diffDlRow label value changed =
    if String.isEmpty value then
        text ""

    else
        div [ class "vd-dl-row" ]
            [ span [ class "vd-dl-label" ] [ text label ]
            , span
                [ class
                    (if changed then
                        "vd-dl-value vd-dl-changed"

                     else
                        "vd-dl-value"
                    )
                ]
                [ text value ]
            ]


diffCapabilitiesColumn : CapabilityDiff -> Html msg
diffCapabilitiesColumn cap =
    let
        escalation =
            if cap.capability_escalated || cap.transitive_capability_escalated then
                span [ class "vd-flag vd-flag-risk" ] [ text "escalated" ]

            else
                span [ class "vd-flag vd-flag-ok" ] [ text "stable" ]
    in
    div [ class "vd-column" ]
        [ div [ class "vd-column-head" ]
            [ text "Capabilities"
            , escalation
            ]
        , div [ class "vd-dl" ]
            [ diffDlRow "Pure / confined"
                ((if cap.from_pure_confined then "confined" else "not confined")
                    ++ " → "
                    ++ (if cap.to_pure_confined then "confined" else "not confined")
                )
                (cap.from_pure_confined && not cap.to_pure_confined)
            , diffDlRow "Transitive pure / confined"
                ((if cap.from_transitive_pure_confined then "confined" else "not confined")
                    ++ " → "
                    ++ (if cap.to_transitive_pure_confined then "confined" else "not confined")
                )
                (cap.from_transitive_pure_confined && not cap.to_transitive_pure_confined)
            ]
        , diffSubhead "Added #[unconfined]"
        , diffFnList cap.added_unconfined_fns "none added"
        , diffSubhead "Removed #[unconfined]"
        , diffFnList cap.removed_unconfined_fns "none removed"
        , div [ class "vd-deltas" ]
            [ diffDeltaChip "unconfined" cap.unconfined_delta
            , diffDeltaChip "unsafe" cap.unsafe_delta
            , diffDeltaChip "extern" cap.extern_delta
            , diffDeltaChip "foreign files" cap.foreign_files_delta
            ]
        ]


diffContractsColumn : ContractDiff -> Html msg
diffContractsColumn con =
    div [ class "vd-column" ]
        [ div [ class "vd-column-head" ]
            [ text "Contracts"
            , if con.contracts_weakened then
                span [ class "vd-flag vd-flag-risk" ] [ text "weakened" ]

              else
                span [ class "vd-flag vd-flag-ok" ] [ text "holding" ]
            ]
        , div [ class "vd-stat-row" ]
            [ diffStat "Unchanged" con.unchanged_functions "vd-stat-ok"
            , diffStat "Added" (List.length con.added_functions) "vd-stat-ok"
            , diffStat "Removed" (List.length con.removed_functions)
                (if List.isEmpty con.removed_functions then "vd-stat-ok" else "vd-stat-risk")
            ]
        , diffSubhead "Weakened"
        , diffFnChangeList con.weakened_functions "none"
        , diffSubhead "Strengthened"
        , diffFnChangeList con.strengthened_functions "none"
        ]


diffStat : String -> Int -> String -> Html msg
diffStat label count cls =
    div [ class "vd-stat" ]
        [ span [ class ("vd-stat-num " ++ cls) ] [ text (String.fromInt count) ]
        , span [ class "vd-stat-label" ] [ text label ]
        ]


diffMetaDepsColumn : DepDiff -> MetadataDiff -> Html msg
diffMetaDepsColumn deps meta =
    let
        depChanges =
            List.length deps.added + List.length deps.removed + List.length deps.changed

        sizeArrow =
            if meta.size_bytes_delta > 0 then
                "+" ++ formatBytes meta.size_bytes_delta

            else if meta.size_bytes_delta < 0 then
                "-" ++ formatBytes (abs meta.size_bytes_delta)

            else
                "±0 B"
    in
    div [ class "vd-column" ]
        [ div [ class "vd-column-head" ]
            [ text "Metadata & Dependencies"
            , if depChanges == 0 && not meta.verification_regressed && not meta.license_changed then
                span [ class "vd-flag vd-flag-ok" ] [ text "stable" ]

              else
                span [ class "vd-flag vd-flag-warn" ] [ text "changed" ]
            ]
        , div [ class "vd-dl" ]
            [ diffDlRow "Verification"
                (meta.from_verification_status
                    ++ " → "
                    ++ meta.to_verification_status
                    ++ (if meta.verification_regressed then " (regressed)" else "")
                )
                (meta.from_verification_status /= meta.to_verification_status)
            , diffDlRow "Couplet"
                (meta.from_couplet_status ++ " → " ++ meta.to_couplet_status)
                (meta.from_couplet_status /= meta.to_couplet_status)
            , diffDlRow "Rattle-guard"
                (meta.from_rattle_guard_status ++ " → " ++ meta.to_rattle_guard_status)
                (meta.from_rattle_guard_status /= meta.to_rattle_guard_status)
            , diffDlRow "License"
                (meta.from_license ++ " → " ++ meta.to_license)
                meta.license_changed
            , diffDlRow "Size delta"
                sizeArrow
                (meta.size_bytes_delta /= 0)
            ]
        , diffSubhead "Dependencies"
        , if depChanges == 0 then
            span [ class "vd-none" ] [ text "no dependency changes" ]

          else
            ul [ class "vd-fn-list" ]
                (List.map (\dep -> li [ class "mono" ] [ text ("+ " ++ dep.name ++ " " ++ dep.version_req) ]) deps.added
                    ++ List.map (\dep -> li [ class "mono" ] [ text ("- " ++ dep.name) ]) deps.removed
                    ++ List.map (\c -> li [ class "mono" ] [ text ("~ " ++ c.name ++ ": " ++ c.from_req ++ " → " ++ c.to_req) ]) deps.changed
                )
        ]



-- TOOLCHAINS VIEW


craterView : Data -> Html Msg
craterView model =
    div [ class "container dir-page" ]
        [ div [ class "dir-header" ]
            [ h1 [ class "dir-title" ] [ text "Ecosystem Crater Dashboard" ]
            , p [ class "dir-sub" ]
                [ text "Compiler-neutral multi-toolchain compatibility: Anthropic Rattle 0.1.0 vs Rattle Foundation v0.1.0-preview.4" ]
            ]
        , case model.crater of
            Nothing ->
                div [ class "state-box" ] [ text "Loading crater data…" ]

            Just crater ->
                let
                    filteredPkgs =
                        let
                            byFilter =
                                case model.craterFilter of
                                    "Proved" ->
                                        List.filter (\p -> p.preview4_status == "proved") crater.packages

                                    "Refused" ->
                                        List.filter (\p -> p.preview4_status == "refused") crater.packages

                                    "Timeout" ->
                                        List.filter (\p -> p.preview4_status == "timeout") crater.packages

                                    _ ->
                                        crater.packages

                            bySearch =
                                if String.isEmpty (String.trim model.craterSearch) then
                                    byFilter

                                else
                                    List.filter
                                        (\p ->
                                            String.contains (String.toLower (String.trim model.craterSearch))
                                                (String.toLower p.name)
                                        )
                                        byFilter
                        in
                        bySearch
                in
                div []
                    [ div [ class "panel", style "margin-bottom" "2rem" ]
                        [ h2 [ class "panel-title" ] [ text "Pass Rate Summary" ]
                        , div [ class "stat-grid" ]
                            [ div [ class "stat-card" ]
                                [ div [ class "stat-label" ] [ text "Pass Rate" ]
                                , div [ class "stat-value" ] [ text (trimFloat crater.pass_rate_pct ++ "%") ]
                                ]
                            , div [ class "stat-card" ]
                                [ div [ class "stat-label" ] [ text "Total Packages" ]
                                , div [ class "stat-value" ] [ text (String.fromInt crater.total) ]
                                ]
                            , div [ class "stat-card" ]
                                [ div [ class "stat-label" ] [ text "Proved" ]
                                , div [ class "stat-value" ] [ text (String.fromInt crater.proved) ]
                                ]
                            , div [ class "stat-card" ]
                                [ div [ class "stat-label" ] [ text "Refused" ]
                                , div [ class "stat-value" ] [ text (String.fromInt crater.refused) ]
                                ]
                            ]
                        , div [ class "stat-grid" ]
                            [ div [ class "stat-card" ]
                                [ div [ class "stat-label" ] [ text "Median Proof Time" ]
                                , div [ class "stat-value" ] [ text (String.fromInt crater.median_ms ++ " ms") ]
                                ]
                            , div [ class "stat-card" ]
                                [ div [ class "stat-label" ] [ text "P95 Proof Time" ]
                                , div [ class "stat-value" ] [ text (String.fromInt crater.p95_ms ++ " ms") ]
                                ]
                            , div [ class "stat-card" ]
                                [ div [ class "stat-label" ] [ text "Total AnTT Steps" ]
                                , div [ class "stat-value" ] [ text (String.fromInt crater.total_steps) ]
                                ]
                            , div [ class "stat-card" ]
                                [ div [ class "stat-label" ] [ text "Compile Errors" ]
                                , div [ class "stat-value" ] [ text (String.fromInt crater.compile_error) ]
                                ]
                            ]
                        ]
                    , div [ class "panel", style "margin-bottom" "2rem" ]
                        [ h2 [ class "panel-title" ] [ text "Failure Buckets" ]
                        , Dict.toList crater.failure_buckets
                            |> List.map
                                (\(bucket, data) ->
                                    div [ class "failure-bucket" ]
                                        [ strong [] [ text bucket ]
                                        , text (": " ++ String.fromInt data.count)
                                        , if not (List.isEmpty data.examples) then
                                            text (" (e.g. " ++ String.join ", " (List.take 3 data.examples) ++ "…)")

                                          else
                                            text ""
                                        ]
                                )
                            |> div [ class "bucket-list" ]
                        ]
                    , div [ class "panel" ]
                        [ div [ class "filter-row" ]
                            [ div [ class "filter-chips" ]
                                [ filterChip "All" model.craterFilter CraterFilterChanged
                                , filterChip "Proved" model.craterFilter CraterFilterChanged
                                , filterChip "Refused" model.craterFilter CraterFilterChanged
                                , filterChip "Timeout" model.craterFilter CraterFilterChanged
                                ]
                            , input
                                [ class "search-input"
                                , type_ "search"
                                , placeholder "Search packages…"
                                , value model.craterSearch
                                , onInput CraterSearchChanged
                                ]
                                []
                            ]
                        , h2 [ class "panel-title" ] [ text "Package Compatibility" ]
                        , if List.isEmpty filteredPkgs then
                            div [ class "state-box" ] [ text "No packages match the current filter." ]

                          else
                            div [ class "tc-list" ]
                                (List.map (craterPackageCard model.copiedCmd) filteredPkgs)
                        ]
                    ]
        ]


craterPackageCard : Maybe String -> CraterPackage -> Html Msg
craterPackageCard copiedCmd pkg =
    div [ class "panel tc-card" ]
        [ div [ class "tc-head" ]
            [ div [ class "tc-title-group" ]
                [ a [ class "tc-title", href ("/seeds/" ++ pkg.name) ] [ text pkg.name ]
                , span [ class "pkg-ver" ] [ text pkg.version ]
                , case pkg.owner_username of
                    Just owner ->
                        span [ class "kind-pill kind-bin" ] [ text ("@" ++ owner) ]

                    Nothing ->
                        text ""
                , span [ class (statusPillClass pkg.preview4_status) ] [ text pkg.preview4_status ]
                ]
            ]
        , div [ class "tc-meta" ]
            [ text ("Downloads: " ++ String.fromInt pkg.downloads)
            , text " · "
            , text ("Proof Steps: " ++ (case pkg.preview4_steps of
                Just steps ->
                    String.fromInt steps

                Nothing ->
                    "—"
                ))
            , text " · "
            , text ("Proof Time: " ++ (case pkg.preview4_ms of
                Just ms ->
                    String.fromInt ms ++ " ms"

                Nothing ->
                    "—"
                ))
            ]
        , if not (String.isEmpty pkg.preview4_error) then
            div [ class "tc-note" ] [ text pkg.preview4_error ]

          else
            text ""
        ]


filterChip : String -> String -> (String -> Msg) -> Html Msg
filterChip label current toMsg =
    button
        [ class ("filter-chip" ++ (if current == label then " filter-chip-active" else ""))
        , type_ "button"
        , onClick (toMsg label)
        ]
        [ text label ]


statusPillClass : String -> String
statusPillClass status =
    case status of
        "proved" ->
            "kind-pill kind-lib"

        "refused" ->
            "kind-pill kind-bin"

        _ ->
            "kind-pill kind-root"


goldView : Data -> Html Msg
goldView model =
    div [ class "container dir-page" ]
        [ div [ class "dir-header" ]
            [ h1 [ class "dir-title" ] [ text "Gold Standard Top 50 Post-Stdlib Verified Stack" ]
            , p [ class "dir-sub" ]
                [ text "Curated domain-specific Rattle packages: machine-checked, zero-sorry-capable, axiom-free verified dependencies." ]
            ]
        , case model.gold of
            Nothing ->
                div [ class "state-box" ] [ text "Loading gold standard data…" ]

            Just gold ->
                let
                    domains =
                        Dict.keys gold.domain_counts
                            |> List.sort

                    filteredPkgs =
                        if model.goldDomainFilter == "All" then
                            gold.packages

                        else
                            List.filter (\p -> p.domain == model.goldDomainFilter) gold.packages
                in
                div []
                    [ div [ class "panel", style "margin-bottom" "2rem" ]
                        [ h2 [ class "panel-title" ] [ text "Ecosystem Headline Stats" ]
                        , div [ class "stat-grid" ]
                            [ div [ class "stat-card" ]
                                [ div [ class "stat-label" ] [ text "Total Seeds" ]
                                , div [ class "stat-value" ] [ text (String.fromInt gold.ecosystem_total_seeds) ]
                                ]
                            , div [ class "stat-card" ]
                                [ div [ class "stat-label" ] [ text "Total Versions" ]
                                , div [ class "stat-value" ] [ text (String.fromInt gold.ecosystem_total_versions) ]
                                ]
                            , div [ class "stat-card" ]
                                [ div [ class "stat-label" ] [ text "Benchmarks" ]
                                , div [ class "stat-value" ] [ text (String.fromInt gold.ecosystem_total_benchmarks) ]
                                ]
                            , div [ class "stat-card" ]
                                [ div [ class "stat-label" ] [ text "Downloads" ]
                                , div [ class "stat-value" ] [ text (String.fromInt gold.ecosystem_total_downloads) ]
                                ]
                            ]
                        ]
                    , div [ class "panel", style "margin-bottom" "2rem" ]
                        [ h2 [ class "panel-title" ] [ text "Domain Filter" ]
                        , div [ class "filter-chips" ]
                            (List.map (\d -> filterChip d model.goldDomainFilter GoldDomainFilterChanged) ("All" :: domains))
                        ]
                    , if List.isEmpty filteredPkgs then
                        div [ class "state-box" ] [ text "No packages in this domain yet." ]

                      else
                        div [ class "gold-list" ]
                            (List.map (goldPackageCard model.copiedCmd) filteredPkgs)
                    ]
        ]


goldPackageCard : Maybe String -> GoldPackage -> Html Msg
goldPackageCard copiedCmd pkg =
    let
        copyCmd =
            "maraca add " ++ pkg.name
    in
    div [ class "panel gold-card" ]
        [ div [ class "gold-head" ]
            [ div [ style "display" "flex", style "align-items" "center", style "flex-wrap" "wrap", style "gap" "6px" ]
                [ span [ class "gold-rank" ] [ text ("#" ++ String.fromInt pkg.rank) ]
                , a [ class "gold-name", href ("/seeds/" ++ pkg.name) ] [ text pkg.name ]
                , span [ class "pkg-ver" ] [ text ("v" ++ pkg.version) ]
                , span [ class (gradeClass pkg.grade) ] [ text pkg.grade ]
                , if pkg.zero_sorry then
                    span [ class "badge-zero-sorry" ] [ text "Zero-Sorry" ]

                  else
                    text ""
                , if not (String.isEmpty pkg.owner) && pkg.owner /= "maraca-registry" then
                    span [ class "badge-external" ] [ text ("@" ++ pkg.owner) ]

                  else
                    text ""
                ]
            , copySnippet copiedCmd copyCmd
            ]
        , div [ class "gold-meta" ]
            [ text pkg.domain
            , text " · "
            , text pkg.proof_tier_label
            , text " · "
            , text (String.fromInt pkg.spec_score ++ "/100")
            ]
        , p [ class "gold-desc" ] [ text pkg.description ]
        , if benchmarkHighlightIsDisplayable pkg.benchmark_highlight then
            div [ class "gold-benchmark" ] [ text ("Benchmark: " ++ pkg.benchmark_highlight) ]

          else
            text ""
        , details [ class "gold-why" ]
            [ summary [] [ text "Why Gold Standard?" ]
            , p [] [ text pkg.why_gold ]
            ]
        ]


-- QA fix: never render a `Benchmark: 0.00x vs baseline` pill. Accept only a
-- non-empty highlight whose leading numeric ratio is strictly positive
-- (e.g. `state_and_transitions: 1.23x vs std` or `fn: 42.0 ns/op`); zero,
-- negative, missing, or unparseable values hide the callout entirely.
benchmarkHighlightIsDisplayable : String -> Bool
benchmarkHighlightIsDisplayable highlight =
    let
        trimmed =
            String.trim highlight
    in
    if String.isEmpty trimmed then
        False

    else
        trimmed
            |> String.split ":"
            |> List.drop 1
            |> List.head
            |> Maybe.withDefault ""
            |> String.trim
            |> leadingRatioToken
            |> Maybe.andThen String.toFloat
            |> Maybe.map (\r -> r > 0)
            |> Maybe.withDefault False


-- Extract the leading numeric token (e.g. `1.23x` or `42.0`) from the text
-- after the function name's colon.
leadingRatioToken : String -> Maybe String
leadingRatioToken rest =
    rest
        |> String.words
        |> List.head
        |> Maybe.andThen (String.toList >> takeWhile isRatioChar >> String.fromList >> validateRatioToken)


takeWhile : (Char -> Bool) -> List Char -> List Char
takeWhile pred chars =
    case chars of
        x :: xs ->
            if pred x then
                x :: takeWhile pred xs

            else
                []

        [] ->
            []


isRatioChar : Char -> Bool
isRatioChar c =
    Char.isDigit c || c == '.'


validateRatioToken : String -> Maybe String
validateRatioToken token =
    if String.isEmpty token then
        Nothing

    else
        Just token


gradeClass : String -> String
gradeClass grade =
    case grade of
        "A+" ->
            "grade-pill grade-a-plus"

        "A" ->
            "grade-pill grade-a"

        "B" ->
            "grade-pill grade-b"

        _ ->
            "grade-pill"


rebuildsPanel : Maybe RebuildsResponse -> Html Msg
rebuildsPanel maybeRebuilds =
    case maybeRebuilds of
        Nothing ->
            text ""

        Just rebuilds ->
            if List.isEmpty rebuilds.rebuilds then
                div [ class "panel rebuilds-panel" ]
                    [ h2 [ class "panel-title" ] [ text "Independent From-Source Bootstrap Rebuilds" ]
                    , p [ class "rebuilds-note" ] [ text "Rebuilds scheduled / in progress. Check back soon for independent verification results." ]
                    ]

            else
                div [ class "panel rebuilds-panel" ]
                    [ h2 [ class "panel-title" ] [ text "Independent From-Source Bootstrap Rebuilds" ]
                    , div [ class "rebuilds-list" ]
                        (List.map rebuildCard rebuilds.rebuilds)
                    ]


rebuildCard : RebuildEntry -> Html Msg
rebuildCard rebuild =
    div [ class "rebuild-card" ]
        [ div [ class "rebuild-head" ]
            [ h3 [ class "rebuild-version" ] [ text (rebuild.version ++ " (" ++ rebuild.target ++ ")") ]
            , if rebuild.exact_match then
                span [ class "rebuild-badge rebuild-match" ] [ text "✓ Byte-for-byte Match" ]

              else
                span [ class "rebuild-badge rebuild-diff" ] [ text "Mismatch" ]
            ]
        , div [ class "rebuild-meta" ]
            [ text ("Commit: " ++ String.left 12 rebuild.commit)
            , text " · "
            , text ("Rebuilt by: " ++ rebuild.rebuilt_by)
            , text " · "
            , text ("Finished: " ++ rebuild.finished_at)
            , text " · "
            , text (String.fromInt rebuild.elapsed_seconds ++ " seconds")
            ]
        , div [ class "rebuild-sha" ]
            [ text ("Expected Rattle SHA-256: " ++ shortHash rebuild.expected_rattle_sha256)
            , br [] []
            , text ("Rebuilt Rattle SHA-256: " ++ shortHash rebuild.rebuilt_rattle_sha256)
            ]
        , div [ class "rebuild-host" ]
            [ text ("Host: " ++ rebuild.host.cpu_model ++ ", " ++ String.fromInt rebuild.host.vcpus ++ " vCPUs, " ++ trimFloat rebuild.host.ram_gb ++ " GB RAM")
            , text " · "
            , text
                (if String.startsWith "rustc " rebuild.host.rustc_version then
                    rebuild.host.rustc_version

                 else
                    "rustc " ++ rebuild.host.rustc_version
                )
            ]
        ]


toolchainsView : Data -> Html Msg
toolchainsView model =
    div [ class "container dir-page" ]
        [ div [ class "dir-header" ]
            [ h1 [ class "dir-title" ] [ text "Rattle + AnTT Toolchains" ]
            , p [ class "dir-sub" ]
                [ text "Prebuilt Stage-5 Rattle + AnTT for x86-64 Linux and Windows (verified by SHA-256 on install), Apple Silicon macOS (aarch64-darwin) via "
                , a [ href "https://github.com/jiayaoqijia/rattle-arm", target "_blank" ] [ text "jiayaoqijia/rattle-arm ↗" ]
                , text ", and community WebAssembly (wasm32) compiler backends."
                ]
            ]
        , rebuildsPanel model.rebuilds
        , if List.isEmpty model.toolchains then
            div [ class "state-box" ] [ text "Loading toolchains…" ]

          else
            let
                stripV s =
                    if String.startsWith "v" s then
                        String.dropLeft 1 s

                    else
                        s

                isWasmTc t =
                    t.build_mode == "wasm-backend" || String.startsWith "wasm32-" t.target

                targetRank t =
                    if t.target == "x86_64-linux" then
                        0

                    else if t.target == "wasm32-proved" then
                        0

                    else if t.target == "aarch64-darwin" then
                        1

                    else if String.contains "windows" t.target then
                        2

                    else
                        3

                groupRank t =
                    if stripV t.version == "0.1.0" && not (isWasmTc t) then
                        0

                    else if String.contains "preview.4" t.version then
                        1

                    else if isWasmTc t then
                        2

                    else if String.contains "alpha" t.version then
                        3

                    else if String.contains "preview.3" t.version then
                        4

                    else if String.contains "preview.2" t.version then
                        5

                    else if String.contains "preview.1" t.version then
                        6

                    else
                        7

                ordered =
                    List.sortBy (\t -> ( groupRank t, targetRank t, t.version )) model.toolchains

                hasExactRebuild t =
                    case model.rebuilds of
                        Nothing ->
                            False

                        Just resp ->
                            List.any
                                (\r ->
                                    r.exact_match
                                        && stripV r.version
                                        == stripV t.version
                                        && r.target
                                        == t.target
                                )
                                resp.rebuilds
            in
            div [ class "tc-list" ]
                (List.map (\t -> toolchainCard model.copiedCmd (hasExactRebuild t) t) ordered)
        ]


toolchainCard : Maybe String -> Bool -> Toolchain -> Html Msg
toolchainCard copiedCmd hasExactRebuild t =
    let
        isMacArm =
            t.target == "aarch64-darwin"

        isWasm =
            t.build_mode == "wasm-backend" || String.startsWith "wasm32-" t.target

        isWasmProved =
            t.target == "wasm32-proved"

        isPreview =
            String.contains "preview" t.version || String.contains "rattle-foundation" t.source_repo

        isMaracaInstallablePreview =
            isPreview && t.target == "x86_64-linux" && String.endsWith ".tar.xz" t.external_url

        isSource =
            t.build_mode == "source" && String.isEmpty t.archive_sha256

        extLabel =
            if String.endsWith ".tar.xz" t.external_url then
                ".tar.xz"

            else if String.endsWith ".tar.gz" t.external_url then
                ".tar.gz"

            else if String.endsWith ".zip" t.external_url then
                ".zip"

            else
                ".tar.zst"

        cmd =
            if isMaracaInstallablePreview then
                "maraca toolchain install " ++ t.version

            else if isPreview && not (String.isEmpty t.external_url) then
                "curl -fsSLO " ++ t.external_url

            else if isWasm then
                "maraca toolchain install " ++ t.version ++ " --target " ++ t.target

            else if isMacArm then
                "maraca toolchain install " ++ t.version ++ " --target aarch64-darwin"

            else
                "maraca toolchain install " ++ t.version

        repoUrl =
            if not (String.isEmpty t.source_repo) then
                t.source_repo

            else if not (String.isEmpty t.external_url) then
                t.external_url

            else
                "https://github.com/anthropics/rattle"
    in
    div [ class "panel tc-card" ]
        [ div [ class "tc-head" ]
            [ div [ class "tc-title-group" ]
                [ h2 [ class "tc-title" ] [ text ("rattle " ++ t.version) ]
                , span [ class (if isMacArm then "kind-pill kind-root" else "kind-pill kind-lib") ] [ text t.target ]
                , if isPreview then
                    span [ class "kind-pill kind-bin" ] [ text "Community Preview · Rattle Foundation" ]

                  else if isWasmProved then
                    span [ class "kind-pill kind-root" ] [ text "WebAssembly · Proved Backend" ]

                  else if isWasm then
                    span [ class "kind-pill kind-bin" ] [ text "WebAssembly Backend" ]

                  else if isMacArm then
                    span [ class "kind-pill kind-bin" ] [ text "Apple Silicon · Prebuilt · Zero Bazel/Homebrew" ]

                  else
                    span [ class "kind-pill kind-lib" ] [ text "Zero External Deps" ]
                , if hasExactRebuild then
                    span [ class "rebuild-badge rebuild-match" ] [ text "✓ Rebuilt from source (exact SHA-256)" ]

                  else
                    text ""
                , if t.size_bytes > 0 then
                    span [ class "pkg-ver" ] [ text (formatBytes t.size_bytes) ]

                  else
                    text ""
                ]
            , div [ class "tc-head-right" ]
                (if isSource then
                    [ a [ class "btn-gold-sm", href repoUrl, target "_blank" ] [ text "jiayaoqijia/rattle-arm ↗" ] ]

                 else
                    [ span [ class "muted-cell" ] [ text (formatCount t.downloads ++ " downloads · " ++ shortTimestamp t.published_at) ]
                    , a [ class "btn-gold-sm", href t.download_url, target "_blank" ] [ text ("Download " ++ extLabel) ]
                    ]
                )
            ]
        , if not (String.isEmpty t.credit) then
            div [ class "tc-credit-box" ]
                ([ strong [] [ text "Attribution: " ]
                 , text t.credit
                 , text " · "
                 , a [ href repoUrl, target "_blank" ] [ text (repoUrl ++ " ↗") ]
                 ]
                    ++ (if isPreview && not (String.isEmpty t.external_url) then
                            [ text " · "
                            , a [ href t.external_url, target "_blank" ] [ text ("Direct release file (" ++ extLabel ++ ") ↗") ]
                            ]

                        else
                            []
                       )
                )

          else
            text ""
        , copySnippet copiedCmd cmd
        , if not (String.isEmpty t.caveat) then
            div [ class "tc-caveat-box" ]
                [ strong [] [ text "Security & proof scope: " ]
                , text t.caveat
                ]

          else
            text ""
        , if isSource then
            text ""

          else
            div [ class "cert-hashes" ]
                [ if String.isEmpty t.rattle_sha256 then
                    text ""

                  else
                    div [ class "hash-row" ]
                        [ span [ class "hash-k" ] [ text (if isMacArm then "Arm64 rattle SHA-256" else "Stage-5 rattle SHA-256") ]
                        , code [ class "hash-v" ] [ text t.rattle_sha256 ]
                        ]
                , if String.isEmpty t.antt_sha256 || t.antt_sha256 == t.archive_sha256 then
                    text ""

                  else
                    div [ class "hash-row" ]
                        [ span [ class "hash-k" ] [ text (if isPreview then "AnTT archive SHA-256" else "AnTT prover SHA-256") ]
                        , code [ class "hash-v" ] [ text t.antt_sha256 ]
                        ]
                , div [ class "hash-row" ]
                    [ span [ class "hash-k" ] [ text ("Archive " ++ extLabel ++ " SHA-256") ]
                    , code [ class "hash-v" ] [ text t.archive_sha256 ]
                    ]
                ]
        ]



-- DOCS / QUICK START VIEW


docsView : Data -> Html Msg
docsView model =
    div [ class "container dir-page" ]
        [ div [ class "dir-header" ]
            [ h1 [ class "dir-title" ] [ text "Documentation & Reference" ]
            , p [ class "dir-sub" ]
                [ text "Why maraca, Seeds/Programs/Roots, proof-pinned maraca.lock, zero-trust [policy] auditing, maraca.toml, and zero-Bazel workflows." ]
            ]
        , div [ class "docs-section" ]
            [ h2 [ class "docs-heading" ] [ text "Why maraca?" ]
            , div [ class "panel docs-trust-card" ]
                (renderMarkdown """
Building with Rattle should not require a 4-hour Bazel bootstrap or blind trust in unverified third-party packages. **maraca** is built specifically for formal-verification workflows — for both human engineers and AI coding swarms:

| Pillar | What maraca provides |
|---|---|
| **Zero-Bazel native driver, zero runtime deps** | Static Linux x86-64 and native macOS Apple Silicon binaries drive `rattle` and `antt` directly (~2s incremental builds). No Bazel, Homebrew, Rust, Python, or external `zstd` needed. |
| **Only formally verified build system (Bazel is not verified)** | Bazel is millions of lines of unverified Java/Starlark. **maraca** replaces Bazel completely and formally proves its build-system & package-manager core in Rattle + AnTT: `maraca_core` (18/18 `#[total]` public functions, 0 axioms, 0 holes) and whole-program-verified x86-64 ELF `maraca_planner` (`maraca install maraca_planner`), proving subcommand routing, zero-Bazel step ordering, stale-cache purging, workspace DAG waves, `[policy]` verdicts, lockfile drift gates, and contract-weakening diffs (leaving only OS child-process spawning outside Rattle 0.1.0's single-process syscall theorem). |
| **Zero-trust server-side verification & honest spec grading** | Unlike tarball-only registries, `maraca.dev` never trusts client-submitted proofs. Every upload is recompiled, proved, and tested from source inside an offline sandbox with its entire transitive dependency closure (`✓ Verified Together`), statically audited for 0 axioms / 0 proof holes, and graded per-`pub fn` for **value-level spec compliance** vs. bounds-only contracts — backed locally by AnTT proof-level mutation testing (`maraca shake --mutate`). |
| **Proof-pinned reproducible lockfile (`maraca.lock`)** | Pins exact versions, tarball/Git commit SHA-256 digests, proof certificates (`proved`, `axioms`, `proof_holes`), and Stage-5 compiler SHA-256. Enforce zero drift in CI via `maraca lock --check`, `--locked`, and offline `--frozen`. |
| **Zero-trust `[policy]` (`used_functional` default)** | Call-site contract auditing lets you adopt partially verified crates (e.g. async runtimes) safely whenever every function **your crate calls** has machine-checked AnTT contracts — or tighten to `full_functional` / `strict` with per-crate allowlists and vacuous-contract rejection. |
| **Proof-Checked SemVer & second-kernel recheck** | `maraca diff --fail-on-weakening` and `maraca update` block upgrades that weaken `ensures`, strengthen `requires`, or add `unsafe`/`extern`. `maraca shake --recheck-core` independently rechecks theorems via `antt-core`. |
| **Workspaces, MCP & AI Agent Swarms** | `[workspace]` monorepos, `maraca plan --json` parallel swarm waves, `maraca impact` reverse-DAG change analysis, `maraca tree --io` capability auditing, `maraca lemmas` (21,969-decl AnTT theorem search), built-in 15-tool MCP stdio server (`maraca mcp`), hosted 13-tool remote MCP (`https://maraca.dev/mcp` incl. `get_contracts`, `get_capabilities`, `diff_versions`), `maraca doctor`, `maraca inspect`, `maraca shake --brief`, `/llms.txt`, `/skill.md`, Stack Builder (`/#/builder`), and `apenugon/maraca@main` GitHub Action. |
| **Sandboxed `Verified Together ✓` Registry + BYO Compiler** | Every upload to `maraca.dev` is re-proved in an isolated sandbox with its transitive closure and tagged with hardware benchmarks — or point `MARACA_RATTLE_DIR` at your own locally bootstrapped `anthropics/rattle` checkout for full trust independence. |
""")
            ]
        , div [ class "docs-section" ]
            [ h2 [ class "docs-heading" ] [ text "Three Kinds of Packages" ]
            , p [ class "docs-lead" ]
                [ text "In maraca, "
                , strong [] [ text "roots grow from seeds" ]
                , text ". Reusable Rattle libraries are "
                , strong [] [ text "Seeds" ]
                , text ", installable executables are "
                , strong [] [ text "Programs" ]
                , text ", and pure mathematical theories and proof libraries are "
                , strong [] [ text "AnTT Roots" ]
                , text ". All three are configured with "
                , code [] [ text "maraca.toml" ]
                , text " (legacy "
                , code [] [ text "Seed.toml" ]
                , text " remains fully supported)."
                ]
            , div [ class "docs-compare-grid" ]
                [ div [ class "panel docs-concept-card" ]
                    [ div [ class "docs-concept-head" ]
                        [ span [ class "kind-pill kind-lib" ] [ text "seed" ]
                        , h3 [ class "docs-concept-title" ] [ text "Rattle Seeds (Libraries)" ]
                        ]
                    , p [ class "docs-concept-body" ]
                        [ text "Reusable proof-carrying Rattle libraries ("
                        , code [] [ text "kind = \"lib\"" ]
                        , text "). Pure functions carry formal "
                        , code [] [ text "requires" ]
                        , text " / "
                        , code [] [ text "ensures" ]
                        , text " contracts checked by AnTT down to x86-64 Linux machine code."
                        ]
                    , ul [ class "docs-concept-list" ]
                        [ li []
                            [ strong [] [ text "Layout: " ]
                            , code [] [ text "maraca.toml" ]
                            , text ", "
                            , code [] [ text "src/lib.rt" ]
                            , text ", "
                            , code [] [ text "specs/*.antt" ]
                            , text ", "
                            , code [] [ text "proofs/*.antt" ]
                            ]
                        , li []
                            [ strong [] [ text "Usage: " ]
                            , code [] [ text "maraca add fin_money" ]
                            , text " then "
                            , code [] [ text "use fin_money::Money;" ]
                            ]
                        , li []
                            [ strong [] [ text "Examples: " ]
                            , a [ href "/seeds/fin_money", onClick (NavigateTo (SeedDetail "fin_money")) ] [ text "fin_money" ]
                            , text ", "
                            , a [ href "/seeds/sha256", onClick (NavigateTo (SeedDetail "sha256")) ] [ text "sha256" ]
                            , text ", "
                            , a [ href "/seeds/rattle_async", onClick (NavigateTo (SeedDetail "rattle_async")) ] [ text "rattle_async" ]
                            ]
                        ]
                    ]
                , div [ class "panel docs-concept-card" ]
                    [ div [ class "docs-concept-head" ]
                        [ span [ class "kind-pill kind-bin" ] [ text "program" ]
                        , h3 [ class "docs-concept-title" ] [ text "Rattle Programs (Binaries)" ]
                        ]
                    , p [ class "docs-concept-body" ]
                        [ text "Runnable CLI applications and tools ("
                        , code [] [ text "kind = \"bin\"" ]
                        , text ") built from verified source directly into "
                        , code [] [ text "~/.local/bin" ]
                        , text " via "
                        , code [] [ text "maraca install" ]
                        , text " — no precompiled third-party binaries."
                        ]
                    , ul [ class "docs-concept-list" ]
                        [ li []
                            [ strong [] [ text "Layout: " ]
                            , code [] [ text "maraca.toml" ]
                            , text " ("
                            , code [] [ text "kind = \"bin\"" ]
                            , text "), "
                            , code [] [ text "src/main.rt" ]
                            , text ", optional "
                            , code [] [ text "bin_name" ]
                            ]
                        , li []
                            [ strong [] [ text "Usage: " ]
                            , code [] [ text "maraca install rattle_frost" ]
                            , text " or "
                            , code [] [ text "maraca run" ]
                            ]
                        , li []
                            [ strong [] [ text "Examples: " ]
                            , a [ href "/seeds/rattle_frost", onClick (NavigateTo (SeedDetail "rattle_frost")) ] [ text "rattle_frost" ]
                            , text ", "
                            , a [ href "/seeds/rzip", onClick (NavigateTo (SeedDetail "rzip")) ] [ text "rzip" ]
                            , text ", "
                            , a [ href "/seeds/andrewframes", onClick (NavigateTo (SeedDetail "andrewframes")) ] [ text "andrewframes" ]
                            ]
                        ]
                    ]
                , div [ class "panel docs-concept-card" ]
                    [ div [ class "docs-concept-head" ]
                        [ span [ class "kind-pill kind-root" ] [ text "root" ]
                        , h3 [ class "docs-concept-title" ] [ text "AnTT Roots (Proof Libraries)" ]
                        ]
                    , p [ class "docs-concept-body" ]
                        [ text "Pure formal mathematics and proof libraries written in AnTT ("
                        , code [] [ text "kind = \"root\"" ]
                        , text ") — analogous to Lean's "
                        , code [] [ text "mathlib" ]
                        , text ". Zero runtime code: only definitions, theorems, algebraic laws, and tactics."
                        ]
                    , ul [ class "docs-concept-list" ]
                        [ li []
                            [ strong [] [ text "Layout: " ]
                            , code [] [ text "maraca.toml" ]
                            , text " ("
                            , code [] [ text "kind = \"root\"" ]
                            , text "), "
                            , code [] [ text "antt-project.json" ]
                            , text ", "
                            , code [] [ text "src/*.antt" ]
                            ]
                        , li []
                            [ strong [] [ text "Usage: " ]
                            , text "Import theorems in specs/proofs via "
                            , code [] [ text "ghost { from ... use ... };" ]
                            ]
                        , li []
                            [ strong [] [ text "Examples: " ]
                            , a [ href "/seeds/antt_std", onClick (NavigateTo (SeedDetail "antt_std")) ] [ text "antt_std" ]
                            , text ", "
                            , a [ href "/seeds/antt_mathlib", onClick (NavigateTo (SeedDetail "antt_mathlib")) ] [ text "antt_mathlib" ]
                            , text ", "
                            , a [ href "/seeds/rattle_contracts", onClick (NavigateTo (SeedDetail "rattle_contracts")) ] [ text "rattle_contracts" ]
                            ]
                        ]
                    ]
                ]
            ]
        , div [ class "docs-section" ]
            [ h2 [ class "docs-heading" ] [ text "Verification Tiers & What Is Actually Proved" ]
            , p [ class "docs-lead" ]
                [ text "Not all verified packages prove the same thing. Every package detail page on maraca.dev separates "
                , strong [] [ text "what is mathematically proved by AnTT" ]
                , text " from "
                , strong [] [ text "what is only tested or trusted outside the kernel" ]
                , text "."
                ]
            , div [ class "panel docs-trust-card" ]
                (renderMarkdown """
| Tier Badge | What It Guarantees | What Remains Outside the Proof |
|---|---|---|
| **★ Fully Spec-Verified** (`full_spec`) | **Highest bar:** 100% of `pub fn`s carry machine-checked, **value-level** AnTT specification contracts (exact spec equations, biconditionals, or full state transitions — not just lengths/bounds), 0 axioms, 0 holes, 0 vacuous clauses. | Whether the mathematical spec in `specs/*.antt` matches your product intent, hardware errata, and OS syscalls inside any `#[unconfined]` IO entrypoint. |
| **◐ Partial (Bounds & Safety)** (`partial_spec`) | 100% of `pub fn`s carry non-vacuous AnTT contracts (`0` axioms, `0` holes) and prove memory/bounds/termination safety, **but** one or more functions only constrain lengths, ranges, empty-input guards, or one-sided `elim ... Err _ ↦ ⊤`. | Full input-output spec compliance on the flagged `bounds_only` functions (listed explicitly on every package page). Run `maraca shake --mutate` to test which contracts survive sabotage! |
| **◐ Partial Functional Proofs** (`partial_functional`) | Some `pub fn`s carry AnTT `requires`/`ensures` contracts; the remaining public functions are proved memory-safe (and `#[total]` where marked) and tested. | Uncontracted functions are not functionally proved against a formal spec — use `used_functional` policy (default) to ensure every function **you** call is proved. |
| **Total & Panic-Free / Memory Safe** | Every function is Rattle-proved free of undefined behavior, buffer overflows, data races, and integer overflow; `#[total]` functions are also proved to terminate and never panic. | End-to-end input/output semantics are checked by unit tests rather than AnTT functional theorems. |
| **✓ Verified Together (N)** | The package **and** all N−1 transitive dependencies were independently re-verified server-side with 0 proof holes under the exact same Stage-5 compiler SHA-256. | Same trusted base as Rattle's threat model (compiler, AnTT kernel, Linux syscall model). |
| **Compiled · Unproved** | Compiles cleanly from Rattle source inside the sandbox (`proved = false`). Clearly badged so unproved programs are never mistaken for verified ones. | No AnTT proof verdict; safety and correctness rely on tests and manual review. |

### Catching Weak Specs: `maraca shake`, Proof-Level Mutation (`--mutate`), `requires` Ablation & Couplet (`--couplet`)

`maraca shake` runs **static spec-compliance grading, `[policy]` auditing, and Couplet uniqueness verification (`notrabbits/rattle-couplet` 0.7.0, including `&[u8]` slices)** automatically alongside Rattle compilation, AnTT proof checking, and unit tests. (`maraca audit` remains available as a fast offline/CI supply-chain gate.)

To test contracts as hard as the code — catching bounds-only promises, `Some N` shadowed-constant patterns, contradictory `requires`, and redundant preconditions — run:

```sh
maraca shake --mutate                        # verify + Couplet + body sabotage + requires ablation
maraca audit --mutate --couplet --sarif      # GitHub Code Scanning SARIF 2.1.0 (MARACA-MUT-SURVIVED, MARACA-REQ-REDUNDANT, MARACA-COUPLET)
maraca audit --protect-specs origin/main     # contract-freeze gate (credit: mysticriverx/maracas)
maraca diff --old-dir v1 --new-dir v2 --prove --fail-on-weakening  # live AnTT kernel refinement proofs (~30 ms/obligation)
```

- **Planted-bug mutation (`--mutate`)** replaces each `pub fn`'s body in an isolated sandbox (`false`, `None`, `Some(0)`, `0`, `[0; N]`, `Vec::new()`, `{ panic!() }` to catch partial-correctness silent-panic gaps, no-op `{}`, or flipped operators) and re-runs AnTT — automatically scrubbing stale `proofs/*.antt` goal imports so manual proof files never cause false kills, and consuming Preview 3's compiler-authoritative `rattle contract-list` JSON v1 (`CONTRACTS-JSON.md`) automatically when available. If a sabotaged mutant still passes, the contract is provably under-specified and `maraca` exits non-zero.
- **`requires`-clause ablation ("Is it needed?")** drops each `requires { ... }` clause one at a time inside the same warm sandbox and flags redundant preconditions (`MARACA-REQ-REDUNDANT`) whose removal still lets the proof pass.
- **Static TCB & threat-model audit (`rattle-guard` 0.4.0, `Krshs90/rattle-guard`, MIT):** Runs server-side on every publish (ignoring any uploader-supplied `rattle-guard.toml`): hard-rejects Trojan Source (`RG024`: Bidi overrides, zero-width chars, mixed-script homoglyphs) before compilation, and blocks `full_spec` on vacuous postconditions (`RG001`), contradictory preconditions (`RG002`), vacuous production `panics_only_if { true }` (`RG013`), misleading constructor patterns (`RG021`), or opaque-type equality (`RG027`).
- **Kernel-checked upgrade refinement (`maraca diff --prove`)** synthesizes contravariant precondition (`old_requires → new_requires`) and covariant postcondition (`old_requires ∧ new_ensures → old_ensures`) obligations and checks them directly in `antt` via `omega`, surfacing concrete kernel counterexamples on unsound weakenings (credit: `dhruvildarji/rattle-audit`).

> **Bring Your Own Compiler:** Rattle's compiler is part of what you trust. You never have to rely on prebuilt toolchains — point `MARACA_RATTLE_DIR=/path/to/rattle/rattle` at your own locally bootstrapped checkout of Rattle and `maraca` will use it automatically.
""")
            ]
        , div [ class "docs-section" ]
            [ h2 [ class "docs-heading" ] [ text "Zero-Trust Dependency Policies ([policy] / [audit])" ]
            , p [ class "docs-lead" ]
                [ text "Every project can enforce strict, fine-grained trust rules over all direct and transitive dependencies in "
                , code [] [ text "maraca.toml" ]
                , text ". A dependency's own "
                , code [] [ text "[policy]" ]
                , text " is always ignored — only your root manifest governs the build. Policies are checked automatically on "
                , code [] [ text "maraca add" ]
                , text ", "
                , code [] [ text "build" ]
                , text ", "
                , code [] [ text "test" ]
                , text ", "
                , code [] [ text "run" ]
                , text ", "
                , code [] [ text "shake" ]
                , text ", and standalone via "
                , code [] [ text "maraca audit" ]
                , text "."
                ]
            , div [ class "panel docs-trust-card" ]
                (renderMarkdown """
### Trust Levels

| Level | Requirements on Every Dependency (Direct & Transitive) |
|---|---|
| `full_spec` | **Strictest bar:** everything in `strict`, **plus** 100% of every crate's `pub fn`s must pass **value-level mathematical spec compliance** (`full_spec` — rejecting `bounds_only` / shape-only / one-sided contracts). |
| `strict` | 0 axioms, 0 holes, 0 unproved, 0 foreign (`extern`), 0 `unsafe`, 0 `#[unconfined]` IO, **and** 100% of every dependency's `pub fn`s carry AnTT functional contracts (`requires`/`ensures`). |
| `full_functional` | 0 axioms, 0 holes, 0 unproved, 0 foreign, **and** 100% of every dependency's `pub fn`s carry AnTT functional contracts. |
| `used_functional` **(default)** | 0 axioms, 0 holes, 0 unproved, 0 foreign, **and every dependency function actually called by your `src/**/*.rt` files must carry functional contracts**. Partially verified crates (e.g., an async runtime) are allowed as long as every function **you** call is functionally proved. |
| `proved` | 0 axioms, 0 holes, 0 unproved, 0 foreign (Rattle-proved memory-safe & bounds-safe; functional contracts optional). |
| `permissive` | Allows unproved/compiled-only packages while still reporting every trust assumption in `maraca audit`. |

### Configuring `[policy]` in `maraca.toml`

Both `[policy]` (snake_case) and `[audit]` (kebab-case, e.g. `allow-axioms`) are accepted:

```toml
[policy]
level = "used_functional"     # default: full_spec | strict | full_functional | used_functional | proved | permissive
require_same_compiler = true  # enforce "Verified Together" (matching compiler SHA-256)

# Explicit zero-trust allowlists (empty by default = deny all):
allow_axioms = []             # axiom names (e.g. "Prim.Axiom.lem") or package names
allow_foreign = []            # packages permitted to use `extern` FFI
allow_unproved = []           # packages permitted to be unproved (`proved = false`)
allow_unsafe = []             # packages permitted to contain `unsafe` blocks
allow_unconfined = []         # packages permitted to declare `#[unconfined]` IO functions
allow_partial_deps = []       # packages exempt from functional contract checks
deny_unsafe = false           # reject `unsafe` even outside `strict` unless allowlisted
deny_unconfined = false       # reject `#[unconfined]` even outside `strict` unless allowlisted
```

### maraca v0.1.26: Online Security Advisories, Auto-Fix & License Policy

maraca v0.1.26 wires the OSV 1.6.0 advisory feed and license policy directly into the day-to-day workflow:

```sh
maraca audit --online --severity high            # advisory gate filtered by severity (informational|low|medium|high|critical)
maraca audit --online --severity medium --fix    # safe lowest-patched SemVer auto-upgrades for affected dependencies
maraca audit --online --fix --dry-run            # preview every auto-upgrade before touching maraca.toml / maraca.lock
```

- **Post-`add`/`update` advisory warnings** — `maraca add` and `maraca update` now print security advisory warnings on stderr right after resolving a version, so you see known CVEs (and their lowest-patched fix) at install time instead of at the next audit.
- **`[policy].allowed_licenses` SPDX allowlist** — an optional SPDX allowlist in `maraca.toml` enforced by `maraca audit`, `maraca add`, and `maraca update`:

```toml
[policy]
allowed_licenses = ["MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "MPL-2.0"]
```

### Example `maraca audit` Output

```text
==================================================================
  MARACA ZERO-TRUST AUDIT  (policy: used_functional)
==================================================================
  [PASS ✓] rattle_async_core v0.4.0  (partial_functional, 13/37 pub fns proved)
           call ✓ rattle_async_core::ring_new  (src/main.rt:3 — functionally verified)
==================================================================
  Result: PASSED ✓
==================================================================
```

Override the policy on any single run with `maraca audit --level full_spec`, `maraca audit --level strict`, or `maraca audit --mutate --json`.

### Quality Score & `score_tenths` (0–1000)

Every package's deterministic Verification-First Quality Score is served with two precisions: `score` (0–100, whole points) and `score_tenths` (0–1000, one-decimal tenths for exact, tie-free ranking). The invariant `score_tenths / 10 == score` always holds; `score_tenths % 10` acts as a deterministic sub-point tie-breaker.

- `GET /api/v1/seeds/:name/score` — full per-dimension breakdown (`score` + `score_tenths` + `max_score`).
- `GET /api/v1/rankings?sort=score` — the registry ranking, ordered by `score_tenths` for tie-free placement.
""")
            ]
        , div [ class "docs-section" ]
            [ h2 [ class "docs-heading" ] [ text "maraca.toml Manifest Reference" ]
            , div [ class "panel docs-trust-card" ]
                (renderMarkdown """
New projects created by `maraca new` or `maraca init` generate **`maraca.toml`** and **`maraca.lock`**. Both `[package]` and `[seed]` headers work interchangeably, and existing projects using `Seed.toml` / `Seed.lock` continue working without changes.

```toml
[package]
name = "my_wallet"
version = "0.1.0"
edition = "2026"
kind = "lib"                  # "lib" (Seed), "bin" (Program), or "root" (AnTT Root)
description = "Formally verified multi-currency wallet with zero-overflow arithmetic."
license = "Apache-2.0"
repository = "https://github.com/you/my_wallet"
keywords = ["finance", "verified"]

[toolchain]
rattle = "0.1.0"
require_proved = true

[dependencies]
fin_money = "^0.2.0"
sha256 = "^0.2.0"

[policy]
level = "used_functional"
```
""")
            ]
        , div [ class "docs-section" ]
            [ h2 [ class "docs-heading" ] [ text "Proof-Pinned Lockfile (maraca.lock)" ]
            , div [ class "panel docs-trust-card" ]
                (renderMarkdown """
`maraca.lock` (legacy `Seed.lock` still readable) pins the entire transitive dependency graph **alongside its formal verification provenance**: exact versions, tarball or Git commit SHA-256 checksums, `proved` / `axioms` / `proof_holes` counts, and the Stage-5 Rattle compiler SHA-256. Commit `maraca.lock` for runnable Programs and applications; optional for reusable Seeds.

```toml
# This file is automatically @generated by maraca.
# It pins exact dependency versions, SHA-256 content digests, and proof provenance.
# Commit maraca.lock for Programs/applications; optional for libraries.

version = 1
rattle_version = "0.1.0"
compiler_sha256 = "f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0"

[[package]]
name = "maraca_core"
version = "0.1.0"
source = "registry+https://maraca.dev"
checksum = "4ccd35f8e5b9fb547c82a8f24059a486bf1ad381492d82b9e7923fa639d8eb70"
proved = true
axioms = 0
proof_holes = 0
dependencies = []
```

### Lockfile Commands & Reproducible CI Flags

- `maraca lock` — resolves the transitive graph, verifies every SHA-256 digest and proof status, prunes unreachable entries, and writes canonical `maraca.lock`.
- `maraca lock --check` — exits `0` iff `maraca.lock` exists and matches `maraca.toml` with zero version, source, checksum, or proof drift (ideal for CI).
- `--locked` (global flag on `build`, `test`, `run`, `shake`, `audit`, `publish`) — refuses to modify `maraca.lock` and fails loudly with `error[E1002]` on any drift.
- `--frozen` (global flag) — implies `--locked` and forbids all network access (100% cache-only air-gapped/reproducible builds).
""")
            ]
        , div [ class "docs-section" ]
            [ h2 [ class "docs-heading" ] [ text "Quickstart (Zero Runtime Dependencies)" ]
            , p [ class "docs-lead" ]
                [ text "All "
                , code [] [ text "maraca" ]
                , text " subcommands drive "
                , code [] [ text "rattle" ]
                , text " and "
                , code [] [ text "antt" ]
                , text " natively on both "
                , strong [] [ text "Linux x86-64" ]
                , text " and "
                , strong [] [ text "macOS Apple Silicon" ]
                , text " — no Bazel, no Homebrew, no Rust, no Python, and no external "
                , code [] [ text "zstd" ]
                , text " required."
                ]
            , div [ class "docs-steps" ]
                [ docStep model.copiedCmd "1" "Install maraca and the prebuilt Rattle 0.1.0 + AnTT toolchain"
                    "Downloads the static `maraca` binary (SHA-256 verified) + pre-checked Rattle 0.1.0 bundle for Linux x86-64 or Apple Silicon macOS. On Windows, use the PowerShell installer instead. Or skip prebuilts entirely by setting `MARACA_RATTLE_DIR=/path/to/rattle/rattle`."
                    "curl -fsSL https://maraca.dev/install.sh | sh"
                , docStep model.copiedCmd "1w" "Windows: install maraca with PowerShell"
                    "Same SHA-256-verified prebuilt toolchain for Windows x86-64, installed via the PowerShell one-liner."
                    "irm https://maraca.dev/install.ps1 | iex"
                , docStep model.copiedCmd "2" "Create a new Seed, Program, or AnTT Root"
                    "Generates `maraca.toml` plus starter source, spec, and proof files. Use `--lib` for a library Seed, `--bin` (default) for a runnable Program, or `--root` for a pure AnTT proof library."
                    "maraca new my_wallet --lib && cd my_wallet"
                , docStep model.copiedCmd "3" "Add verified dependencies from maraca.dev"
                    "Fetches and SHA-256 verifies dependencies into `~/.maraca/cache/seeds/`, updates `maraca.lock`, and checks your `[policy]` immediately."
                    "maraca add fin_money && maraca add sha256"
                , docStep model.copiedCmd "4" "Prove contracts, run tests, and audit dependencies"
                    "Proves every AnTT obligation (0 axioms, 0 holes), runs all executable tests, enforces your `[policy]`, and prints a Verification Certificate (~2s incremental)."
                    "maraca shake && maraca audit"
                , docStep model.copiedCmd "5" "Install verified Rattle Programs from source"
                    "Downloads, verifies, compiles natively, and installs executable binaries into `~/.local/bin`."
                    "maraca install rattle_frost"
                , docStep model.copiedCmd "6" "Benchmark performance & publish hardware-tagged results"
                    "Runs `benches/bench.rt` natively and prints nanosecond/throughput timings. Pass `--publish` after signing in to attach verified hardware timings to your package page."
                    "maraca bench"
                , docStep model.copiedCmd "7" "Sign in and publish your verified package to maraca.dev"
                    "Create an account at `maraca.dev/#/tokens`, mint a scoped `mrc_...` token, log in, and publish. The registry re-verifies your source tarball and transitive deps inside an isolated x86-64 sandbox."
                    "maraca login --token mrc_... && maraca publish"
                ]
            ]
        , div [ class "docs-section" ]
            [ h2 [ class "docs-heading" ] [ text "Contracts Document API & `maraca capabilities`" ]
            , p [ class "docs-lead" ]
                [ text "Every published version ships a machine-readable "
                , strong [] [ text "Contracts Document" ]
                , text " — per-"
                , code [] [ text "pub fn" ]
                , text " "
                , code [] [ text "requires" ]
                , text " / "
                , code [] [ text "ensures" ]
                , text " clauses, their spec-strength grade, IO/FFI capability counts, Couplet uniqueness grades, and mutation-testing kill rate — all for one exact pinned version."
                ]
            , div [ class "panel docs-trust-card" ]
                (renderMarkdown """
### `GET /api/v1/seeds/:name/versions/:version/contracts`

Returns the `maraca-contracts-v1` schema for one exact published version (no tarball unpacking, no local toolchain required). `GET /api/v1/seeds/:name/contracts` is a convenience alias that resolves the latest published version.

```sh
curl -fsSL "https://maraca.dev/api/v1/seeds/fin_money/versions/0.2.0/contracts"
curl -fsSL "https://maraca.dev/api/v1/seeds/fin_money/contracts"          # latest version
```

| Field | Contents |
|---|---|
| `schema` | Always `"maraca-contracts-v1"` — stable, versioned shape |
| `seed`, `version`, `kind`, `yanked`, `published_at`, `tarball_sha256` | Pinning metadata so CI can fail on drift |
| `status` | `verified`, `unverified`, or `no_contracts` |
| `verification` | `proved`, `proof_tier`, `axioms`, `proof_holes`, `compiler_sha256`, Couplet grades, mutation-testing kill rate |
| `capabilities` | `unconfined_fn_count`, `unsafe_fn_count`, `extern_fn_count`, `foreign_files` — a fast IO/FFI surface audit |
| `summary` | `pub_fn_count`, `total_fn_count`, `never_panics_fn_count`, `contracted_fn_count`, `full_spec_fn_count`, `bounds_only_fn_count`, `vacuous_fn_count`, `spec_files_count` |
| `functions[]` | Per-`pub fn` declaration plus `requires` / `ensures` clauses, `strength` grade (`full_spec`, `bounds_only`, `vacuous`, or `none`), the grading `reason`, and `total` / `never_panics` / `unconfined` / `unsafe_fn` flags |
| `spec_theorems[]` | Public `pub` declarations extracted from `specs/*.antt` (theorem/abbrev signatures your `ensures` clauses lean on) |

The same document powers the hosted MCP tools **`get_contracts`** (`{"seed": "<name>", "version": "<optional>"}`), **`get_capabilities`** (`{"seed": "<name>", "version": "<optional>"}`), and **`diff_versions`** (`{"seed": "<name>", "from": "<version1>", "to": "<version2>"}`), so agents and CI use one identical shape whether they call REST, MCP, or the CLI. Per-version capabilities are also available at `GET /api/v1/seeds/:name/versions/:version/capabilities` (`maraca-capabilities-v1`).

### `maraca capabilities [path] [--json]`

Prints the local capability surface for a project directory (or the current one) and its resolved dependencies without building: every `#[unconfined]` IO function, `unsafe` block/function, `extern`/FFI declaration, and non-Rattle foreign source file (`.c`/`.h`/`.cpp`/`.s`/`.rs`), explicitly marking unfetched dependencies `unknown` rather than `none`. `maraca add` and `maraca update` also warn on stderr whenever a dependency introduces or gains capabilities.

```sh
maraca capabilities                 # human-readable report for the current project + deps
maraca capabilities ../my_seed      # any Rattle project directory
maraca capabilities --json          # maraca-capabilities-v1 JSON report for CI
```

Use it as a pre-publish gate or to answer "what does this crate and its dependency closure actually touch outside the kernel?" in one line.

### Related CLI

| Command | Description |
|---|---|
| `maraca capabilities [path] [--json]` | Capability surface audit for a local project and deps (`#[unconfined]`, `unsafe`, `extern`, foreign files) |
| `maraca advisories [seed] [--severity <LVL>] [--json]` | Query live OSV 1.6.0 Security Advisories from maraca.dev (also runs automatically in `maraca audit --online`) |
| `maraca init [--from <Rattle.json, rattlebell.json, rtly.toml, or Seed.toml>] [--agents] [--ci]` | Migrate an existing manifest into `maraca.toml` without touching source files; `--agents` writes a non-clobbering `AGENTS.md` |
| `maraca inspect <seed> [--json]` | Print public types, `pub fn`, `requires`/`ensures`, and `specs/*.antt` |
""")
            ]
        , div [ class "docs-section", id "cargo-rattle" ]
            [ h2 [ class "docs-heading" ] [ text "Use with cargo rattle (RFC 0000 Index)" ]
            , p [ class "docs-lead" ]
                [ text "Upstream "
                , code [] [ text "cargo rattle" ]
                , text " includes "
                , code [] [ text "maraca" ]
                , text " as a built-in known index ("
                , code [] [ text "https://maraca.dev/rattle-index/" ]
                , text "). Set it as your default registry in "
                , code [] [ text ".rattle/config.toml" ]
                , text " (project) or "
                , code [] [ text "~/.rattle/config.toml" ]
                , text " (global):"
                ]
            , div [ class "panel docs-trust-card" ]
                (renderMarkdown """
```toml
registry.default = "maraca"
```

### One-off usage without config

```sh
cargo rattle search --index maraca bech32
cargo rattle add bech32 --index maraca
cargo rattle audit --index maraca
```

### Explicit URL form (any RFC 0000 client)

```sh
cargo rattle search --index https://maraca.dev/rattle-index/ bech32
cargo rattle add bech32 --index https://maraca.dev/rattle-index/
```

The index serves canonical RFC 0000 JSON Lines records with ETag/304 support and deterministic ZIP 2.0 archives for fast incremental syncs and reproducible builds.
""")
            ]
        , div [ class "docs-section" ]
            [ h2 [ class "docs-heading" ] [ text "CLI Reference & AI Agent Integration" ]
            , div [ class "panel docs-trust-card" ]
                (renderMarkdown """
### Full Command Reference

| Command | Description |
|---|---|
| `maraca new <name> [--lib / --bin / --root]` | Scaffold a new project with `maraca.toml`, specs, and proofs |
| `maraca init` | Initialize `maraca.toml` in the current directory |
| `maraca add <name>[@ver]` / `--git <url> --rev <sha>` | Add policy-checked registry or SHA-pinned Git dependencies (v0.1.26: prints security advisory warnings on stderr after resolution) |
| `maraca build` / `maraca test` / `maraca run` | Native zero-Bazel build, test, and execution (`--workspace` supported) |
| `maraca shake [--mutate / --couplet / --protect-specs <ref> / --sarif / --workspace / --brief / --recheck-core]` | Full AnTT proof check, Couplet 0.8.0 uniqueness, spec-strength grade, `[policy]` audit, `--mutate` sabotage + `requires` ablation, contract-freeze gate, SARIF 2.1.0, and `antt-core` second kernel |
| `maraca audit [--level <LVL> / --mutate / --couplet / --protect-specs <ref> / --sarif / --online / --severity <LVL> / --fix / --dry-run / --workspace]` | Fast offline/CI zero-trust policy & contract-strength gate (`full_spec`, `strict`, `full_functional`, `used_functional`, `proved`, `permissive`) + SARIF 2.1.0; v0.1.26: `--online` advisory severity filter, safe lowest-patched auto-upgrades (`--fix`, `--dry-run` preview), and `[policy].allowed_licenses` SPDX enforcement |
| `maraca diff <pkg> <v1> <v2> [--prove] [--fail-on-weakening]` | Contract-aware SemVer diff + live AnTT kernel refinement proofs (`--prove`, ~30 ms/obligation with concrete counterexamples) |
| `maraca update [--dry-run / --json]` | Proof-checked SemVer upgrades that automatically block contract weakening (v0.1.26: prints OSV security advisory warnings on stderr after upgrade) |
| `maraca plan [--json]` | Deterministic topological parallel execution waves for `[workspace]` agent swarms |
| `maraca impact <member...> [--json]` | Workspace reverse-DAG impact analysis computing transitive downstream dependents in re-verification order |
| `maraca tree [--io / --json]` | Visual dependency tree with optional `--io` audit scanning `#[unconfined]`, `unsafe`, and `extern` surfaces |
| `maraca lemmas [query] [--scope all / toolchain / local / deps]` | Search 21,969+ exported AnTT lemmas, theorems, abbrevs, and data types with copy-pasteable `from … use …` imports |
| `maraca fmt [--check]` / `maraca doc [--html]` | Format `.antt` files and generate contract-first API documentation |
| `maraca lock [--check / --frozen]` | Generate, refresh, or assert zero drift in proof-pinned `maraca.lock` (`--locked` / `--frozen` work globally) |
| `maraca doctor [--json]` | Verify toolchain, compiler SHA-256, `antt-core`, lockfile, and formally proved `maraca_planner` ELF |
| `maraca mcp` | Built-in Model Context Protocol stdio server (15 native tools for AI agents) |
| `maraca install <program>` | Compile and install a published Program from source (e.g. `maraca install maraca_planner`) |
| `maraca bench [--publish]` | Run and optionally publish hardware-tagged benchmarks |
| `maraca search <q>` / `maraca info` / `maraca inspect` | Discover packages and inspect public signatures, contracts, and `specs/*.antt` (registry quality scores expose `score` 0–100 and `score_tenths` 0–1000 via `GET /api/v1/seeds/:name/score` and `GET /api/v1/rankings`) |
| `maraca publish [--workspace]` / `maraca yank <name>` | Publish verified packages or yank a version you own |
| `maraca toolchain <install/list/active/package>` | Manage local or prebuilt Rattle + AnTT toolchains |
| `maraca login` / `maraca whoami` | Authenticate with `maraca.dev` via scoped API token |

### Only Formally Verified Build System (`maraca_core` + `maraca_planner`)

**Bazel is not verified** — **maraca** is the only Rattle build system whose own build-step planner, stale-cache purge invariant, workspace DAG wave scheduler, zero-trust `[policy]` evaluator, and contract-weakening classifier are formally proved in Rattle + AnTT (`maraca_core`, 18/18 `#[total]` public functions functionally verified, 0 axioms, 0 holes) and compiled to a whole-program-verified x86-64 Linux ELF Program (`maraca_planner`, leaving only OS child-process spawning outside Rattle 0.1.0's single-process syscall model). Install it to activate verified planning across `maraca plan`, `audit`, `diff`, and `doctor`:

```sh
maraca install maraca_planner
maraca doctor
```

### Built for AI Coding Agents, Swarms & CI

- **Built-in MCP Server (`maraca mcp`)** — Zero-dependency JSON-RPC 2.0 stdio server exposing 15 structured tools (`maraca_search`, `maraca_inspect`, `maraca_shake`, `maraca_audit`, `maraca_diff`, `maraca_plan`, `maraca_impact`, `maraca_tree`, `maraca_lemmas`, `maraca_doc`, `maraca_doctor`, `maraca_lock`, `maraca_check_advisories`, `maraca_verify_log`, `maraca_capabilities`) directly to Claude Code, Cursor, Codex, and Antigravity.
- **Hosted Remote MCP (13 tools)** — Zero-auth Streamable HTTP server at `https://maraca.dev/mcp` exposing 13 read-only tools (`maraca_search_seeds`, `maraca_get_seed`, `maraca_get_score`, `maraca_rankings`, `maraca_get_interface`, `maraca_list_toolchains`, `maraca_verify_log`, `check_advisories`, `rewrite_list_targets`, `rewrite_get_target`, `get_contracts`, `get_capabilities`, `diff_versions`). Try the Interactive Stack Builder at [/#/builder](/#/builder) for multi-package dependency planning.
- **Contracts Documents & Capability Audits (`maraca capabilities`)** — `maraca capabilities [path] [--json]` prints every `#[unconfined]` IO entrypoint, `unsafe`/`extern` surface, and non-Rattle foreign file across the local crate and its dependencies without building (and `add`/`update` warn on capability gains); per-version contracts & capability counts ship over REST at `GET /api/v1/seeds/:name/versions/:version/contracts` (`maraca-contracts-v1`) and per-version capabilities at `GET /api/v1/seeds/:name/versions/:version/capabilities` (`maraca-capabilities-v1`), available via REST, the hosted MCP tool `get_contracts`, and `maraca capabilities`.
- **Instant AnTT Theorem Search (`maraca lemmas`)** — Indexes 21,969+ exported AnTT lemmas across `std.*`, `native.*`, `Rattle.core.*`, `Rattle.std.*`, and workspace deps in `<0.1s` with copy-pasteable `from … use …` imports.
- **Dependency I/O Auditing & Impact Analysis (`maraca tree --io`, `maraca impact`)** — Inspect transitive `#[unconfined]`/`unsafe`/`extern` capability surfaces and compute exact downstream re-verification plans for monorepo edits.
- **Parallel Swarm Waves (`maraca plan --json`)** — Computes level-order topological waves for `[workspace]` repositories so multi-agent swarms can prove and test independent crates concurrently.
- **GitHub Actions CI (`apenugon/maraca@main`)** — Built-in composite CI action (`action.yml`) installing `maraca` + the pinned Rattle 0.1.0 toolchain with caching and deterministic reproducible publish tarballs (`mtime=0`, sorted entries, `uid/gid=0`).
- **`/llms.txt` & `/skill.md`** — Live registry catalog and ready-to-load Agent Skill at `https://maraca.dev/llms.txt` and `https://maraca.dev/skill.md`.
- **Structured JSON & Compact Diagnostics** — Pass `--json` to `search`, `info`, `inspect`, `shake`, `audit`, `diff`, `update`, `plan`, `impact`, `tree`, `lemmas`, `doctor`, `bench`, `add`, and `publish`, and `maraca shake --brief` for token-efficient file:line proof goals.
""")
            ]
        ]


docStep : Maybe String -> String -> String -> String -> String -> Html Msg
docStep copiedCmd num title desc cmd =
    div [ class "panel doc-step" ]
        [ div [ class "doc-num" ] [ text num ]
        , div [ class "doc-step-body" ]
            [ h3 [ class "doc-step-title" ] [ text title ]
            , p [ class "doc-step-desc" ] (renderInline desc)
            , copySnippet copiedCmd cmd
            ]
        ]



-- MARKDOWN RENDERER (headings, fenced code, lists, inline `code` & **bold**)


renderMarkdown : String -> List (Html msg)
renderMarkdown md =
    parseBlocks (String.lines (String.replace "\r\n" "\n" md)) []


parseBlocks : List String -> List (Html msg) -> List (Html msg)
parseBlocks lines acc =
    case lines of
        [] ->
            List.reverse acc

        line :: rest ->
            let
                t =
                    String.trim line
            in
            if String.startsWith "```" t then
                let
                    ( codeLines, after ) =
                        pullCode rest []
                in
                parseBlocks after
                    (pre [ class "md-code" ] [ code [] [ text (String.join "\n" codeLines) ] ] :: acc)

            else if String.startsWith "### " t then
                parseBlocks rest (h3 [ class "md-h3" ] (renderInline (String.dropLeft 4 t)) :: acc)

            else if String.startsWith "## " t then
                parseBlocks rest (h2 [ class "md-h2" ] (renderInline (String.dropLeft 3 t)) :: acc)

            else if String.startsWith "# " t then
                parseBlocks rest (h1 [ class "md-h1" ] (renderInline (String.dropLeft 2 t)) :: acc)

            else if String.startsWith "- " t || String.startsWith "* " t then
                let
                    ( items, after ) =
                        pullList rest [ String.dropLeft 2 t ]
                in
                parseBlocks after
                    (ul [ class "md-ul" ] (List.map (\i -> li [] (renderInline i)) items) :: acc)

            else if String.startsWith "> " t then
                let
                    ( quoteLines, after ) =
                        pullQuote rest [ String.dropLeft 2 t ]
                in
                parseBlocks after
                    (blockquote [ class "md-quote" ] (renderInline (String.join " " quoteLines)) :: acc)

            else if isTableHeader t rest then
                let
                    ( bodyRows, after ) =
                        pullTableRows (List.drop 1 rest) []

                    headers =
                        splitTableRow t
                in
                parseBlocks after
                    (div [ class "table-wrap" ]
                        [ table [ class "md-table" ]
                            [ thead []
                                [ tr [] (List.map (\h -> th [] (renderInline h)) headers) ]
                            , tbody []
                                (List.map
                                    (\row -> tr [] (List.map (\cell -> td [] (renderInline cell)) (splitTableRow row)))
                                    bodyRows
                                )
                            ]
                        ]
                        :: acc
                    )

            else if String.isEmpty t then
                parseBlocks rest acc

            else
                let
                    ( paraLines, after ) =
                        pullPara rest [ t ]
                in
                parseBlocks after
                    (p [ class "md-p" ] (renderInline (String.join " " paraLines)) :: acc)


isTableHeader : String -> List String -> Bool
isTableHeader line rest =
    String.contains "|" line
        && (case rest of
                sep :: _ ->
                    isTableSeparator (String.trim sep)

                [] ->
                    False
           )


isTableSeparator : String -> Bool
isTableSeparator s =
    String.contains "-" s
        && String.contains "|" s
        && String.all (\c -> c == '|' || c == '-' || c == ':' || c == ' ') s


splitTableRow : String -> List String
splitTableRow row =
    let
        trimmed =
            String.trim row

        noLead =
            if String.startsWith "|" trimmed then
                String.dropLeft 1 trimmed

            else
                trimmed

        noTrail =
            if String.endsWith "|" noLead then
                String.dropRight 1 noLead

            else
                noLead
    in
    List.map String.trim (String.split "|" noTrail)


pullTableRows : List String -> List String -> ( List String, List String )
pullTableRows lines acc =
    case lines of
        [] ->
            ( List.reverse acc, [] )

        l :: rest ->
            let
                t =
                    String.trim l
            in
            if String.isEmpty t || not (String.contains "|" t) then
                ( List.reverse acc, lines )

            else
                pullTableRows rest (t :: acc)


pullQuote : List String -> List String -> ( List String, List String )
pullQuote lines acc =
    case lines of
        [] ->
            ( List.reverse acc, [] )

        l :: rest ->
            let
                t =
                    String.trim l
            in
            if String.startsWith "> " t then
                pullQuote rest (String.dropLeft 2 t :: acc)

            else
                ( List.reverse acc, lines )


pullCode : List String -> List String -> ( List String, List String )
pullCode lines acc =
    case lines of
        [] ->
            ( List.reverse acc, [] )

        l :: rest ->
            if String.startsWith "```" (String.trim l) then
                ( List.reverse acc, rest )

            else
                pullCode rest (l :: acc)


pullList : List String -> List String -> ( List String, List String )
pullList lines acc =
    case lines of
        [] ->
            ( List.reverse acc, [] )

        l :: rest ->
            let
                t =
                    String.trim l
            in
            if String.startsWith "- " t || String.startsWith "* " t then
                pullList rest (String.dropLeft 2 t :: acc)

            else
                ( List.reverse acc, lines )


pullPara : List String -> List String -> ( List String, List String )
pullPara lines acc =
    case lines of
        [] ->
            ( List.reverse acc, [] )

        l :: rest ->
            let
                t =
                    String.trim l
            in
            if
                String.isEmpty t
                    || String.startsWith "#" t
                    || String.startsWith "```" t
                    || String.startsWith "- " t
                    || String.startsWith "* " t
                    || String.startsWith "> " t
                    || isTableHeader t rest
            then
                ( List.reverse acc, lines )

            else
                pullPara rest (t :: acc)


renderInline : String -> List (Html msg)
renderInline str =
    renderInlineCode (String.split "`" str) False


renderInlineCode : List String -> Bool -> List (Html msg)
renderInlineCode parts inCode =
    case parts of
        [] ->
            []

        part :: rest ->
            if inCode then
                code [ class "md-inline-code" ] [ text part ] :: renderInlineCode rest False

            else
                renderBold (String.split "**" part) False ++ renderInlineCode rest True


renderBold : List String -> Bool -> List (Html msg)
renderBold parts inBold =
    case parts of
        [] ->
            []

        part :: rest ->
            if inBold then
                strong [] (renderLinks part) :: renderBold rest False

            else
                renderLinks part ++ renderBold rest True


renderLinks : String -> List (Html msg)
renderLinks str =
    case String.indexes "](" str of
        [] ->
            [ text str ]

        midIdx :: _ ->
            let
                beforeMid =
                    String.left midIdx str

                afterMid =
                    String.dropLeft (midIdx + 2) str
            in
            case List.reverse (String.indexes "[" beforeMid) of
                openIdx :: _ ->
                    case String.indexes ")" afterMid of
                        closeIdx :: _ ->
                            let
                                prefix =
                                    String.left openIdx beforeMid

                                label =
                                    String.dropLeft (openIdx + 1) beforeMid

                                url =
                                    String.left closeIdx afterMid

                                suffix =
                                    String.dropLeft (closeIdx + 1) afterMid

                                linkNode =
                                    if String.startsWith "http://" url || String.startsWith "https://" url then
                                        a [ href url, target "_blank" ] [ text label ]

                                    else
                                        text ("[" ++ label ++ "](" ++ url ++ ")")
                            in
                            (if String.isEmpty prefix then
                                []

                             else
                                [ text prefix ]
                            )
                                ++ (linkNode :: renderLinks suffix)

                        [] ->
                            [ text str ]

                [] ->
                    [ text str ]



-- FOOTER


footerView : Data -> Html Msg
footerView model =
    footer [ class "site-footer" ]
        [ div [ class "footer-inner" ]
            [ div [ class "footer-left" ]
                [ strong [] [ text "maraca.dev" ]
                , span [ class "footer-sep" ] [ text "·" ]
                , span [] [ text "Unofficial community Rattle registry (not affiliated with Anthropic)" ]
                , span [ class "footer-sep" ] [ text "·" ]
                , span [ class "mono" ]
                    [ text (String.fromInt model.health.verified_seeds ++ "/" ++ String.fromInt model.health.total_seeds ++ " proved") ]
                ]
            , div [ class "footer-links" ]
                [ a [ href "/seeds", onClick (NavigateTo SeedsList) ] [ text "Seeds" ]
                , a [ href "/programs", onClick (NavigateTo Programs) ] [ text "Programs" ]
                , a [ href "/roots", onClick (NavigateTo Roots) ] [ text "AnTT Roots" ]
                , a [ href "/toolchains", onClick (NavigateTo Toolchains) ] [ text "Toolchains" ]
                , a [ href "/#/builder", onClick (NavigateTo (BuilderRoute [])) ] [ text "Stack Builder" ]
                , a [ href "/tokens", onClick (NavigateTo Account) ] [ text "API Tokens" ]
                , a [ href "https://discord.gg/ZqFTvpWVJ", target "_blank" ] [ text "Discord ↗" ]
                , a [ href "https://github.com/apenugon/maraca", target "_blank" ] [ text "maraca CLI ↗" ]
                , a [ href "https://github.com/apenugon/maraca-registry", target "_blank" ] [ text "Registry Source ↗" ]
                , a [ href "https://github.com/anthropics/rattle", target "_blank" ] [ text "Rattle ↗" ]
                , a
                    [ class "footer-star"
                    , href "https://github.com/apenugon/maraca"
                    , target "_blank"
                    , rel "noopener"
                    , title "Star maraca on GitHub"
                    ]
                    [ text "★ Star maraca on GitHub ↗" ]
                ]
            ]
        ]



-- STACK BUILDER


builderView : Data -> Html Msg
builderView model =
    let
        qLower =
            String.toLower (String.trim model.builderQuery)

        matches s =
            String.isEmpty qLower
                || String.contains qLower (String.toLower s.name)
                || String.contains qLower (String.toLower s.description)
                || List.any (\k -> String.contains qLower (String.toLower k)) s.keywords

        pool =
            if String.isEmpty qLower then
                model.allPackages

            else
                model.allPackages ++ model.builderResults

        results =
            pool
                |> List.filter matches
                |> List.sortBy (\s -> negate s.scoreTenths)

        selectedSeeds =
            List.filterMap (\name -> List.head (List.filter (\s -> s.name == name) pool)) model.builderSelected

        missingNames =
            List.filter (\n -> not (List.member n (List.map .name pool))) model.builderSelected

        snippet =
            builderSnippetFor model.builderTab model.builderSelected selectedSeeds

        totalCount =
            List.length model.builderSelected

        provedCount =
            List.length (List.filter .proved selectedSeeds)

        licenseCount =
            List.length
                (uniqueKeepOrderLocal
                    (List.map (\s -> String.trim s.license)
                        (List.filter (\s -> not (String.isEmpty (String.trim s.license))) selectedSeeds)
                    )
                )

        lowestScoreLabel =
            case List.filter (\s -> s.scoreTenths > 0) selectedSeeds of
                [] ->
                    "n/a"

                seeds ->
                    formatScoreTenths (List.minimum (List.map .scoreTenths seeds) |> Maybe.withDefault 0)

        emptyState =
            List.isEmpty pool && String.isEmpty qLower

        anyFetching =
            emptyState || not model.builderResultsLoaded
    in
    div [ class "container builder-page" ]
        [ div [ class "builder-header" ]
            [ h1 [ class "builder-title" ] [ text "Stack Builder" ]
            , p [ class "builder-sub" ]
                [ text "Pick verified packages, inspect their combined proof tiers, licenses, and scores, then copy ready-to-paste snippets for maraca CLI, maraca.toml, cargo-rattle, or Bazel bzlmod. Share your stack with a deep link." ]
            ]
        , div [ class "builder-layout" ]
            [ div [ class "builder-col-left" ]
                [ div [ class "builder-panel" ]
                    [ input
                        [ class "builder-search-input"
                        , type_ "search"
                        , placeholder "Search verified seeds (e.g. tls, json, async)…"
                        , value model.builderQuery
                        , onInput BuilderQueryChanged
                        ]
                        []
                    ]
                , div [ class "builder-presets" ]
                    [ span [ class "builder-presets-label" ] [ text "Starter stacks:" ]
                    , div [ class "builder-presets-row" ]
                        (List.map
                            (\( label, pkgs ) ->
                                button
                                    [ class "builder-preset-btn"
                                    , type_ "button"
                                    , onClick (BuilderApplyPreset pkgs)
                                    , title ("Add " ++ String.join ", " pkgs ++ " to your stack")
                                    ]
                                    [ text label ]
                            )
                            stackPresets
                        )
                    ]
                , div [ class "builder-panel" ]
                    [ div [ class "builder-panel-head" ]
                        [ h2 [ class "builder-panel-title" ] [ text "Verified packages" ]
                        , span [ class "builder-panel-count" ]
                            [ text
                                (if String.isEmpty qLower then
                                    String.fromInt (List.length results) ++ " packages"

                                 else
                                    String.fromInt (List.length results) ++ " matches"
                                )
                            ]
                        ]
                    , if List.isEmpty results then
                        div [ class "state-box" ]
                            [ text
                                (if anyFetching then
                                    "Loading verified seeds…"

                                 else
                                    "No verified seeds match “" ++ String.trim model.builderQuery ++ "”."
                                )
                            ]

                      else
                        div [ class "builder-pkg-list" ]
                            (List.map (builderPickRow model.builderSelected) (List.take 200 results))
                    ]
                ]
            , div [ class "builder-col-right" ]
                [ div [ class "builder-panel" ]
                    [ div [ class "builder-panel-head" ]
                        [ h2 [ class "builder-panel-title" ] [ text ("Selected stack (" ++ String.fromInt totalCount ++ ")") ]
                        , if totalCount > 0 then
                            button
                                [ class "builder-clear-btn"
                                , type_ "button"
                                , onClick BuilderClearSelection
                                ]
                                [ text "Clear" ]

                          else
                            text ""
                        ]
                    , if List.isEmpty model.builderSelected then
                        p [ class "builder-empty-note" ]
                            [ text "Nothing selected yet — search on the left, or start from a one-click starter stack above." ]

                      else
                        div [ class "builder-pills" ]
                            (List.map
                                (\name ->
                                    span [ class "builder-sel-pill" ]
                                        [ a
                                            [ class "builder-sel-pill-name"
                                            , href ("/#/seeds/" ++ name)
                                            , onClick (NavigateTo (SeedDetail name))
                                            ]
                                            [ text name ]
                                        , button
                                            [ class "builder-sel-pill-x"
                                            , type_ "button"
                                            , onClick (BuilderTogglePkg name)
                                            , title ("Remove " ++ name ++ " from stack")
                                            ]
                                            [ text "×" ]
                                        ]
                                )
                                model.builderSelected
                            )
                    , if not (List.isEmpty missingNames) then
                        p [ class "builder-missing-note" ]
                            [ text ("Loading metadata for: " ++ String.join ", " missingNames) ]

                      else
                        text ""
                    , div [ class "builder-share-row" ]
                        [ button
                            [ class "builder-share-btn"
                            , type_ "button"
                            , onClick BuilderCopyShareUrl
                            ]
                            [ text
                                (if model.builderCopiedShare then
                                    "Share URL copied ✓"

                                 else
                                    "Copy Share URL"
                                )
                            ]
                        , span [ class "builder-share-url" ]
                            [ text ("https://maraca.dev/#" ++ builderShareHash model.builderSelected) ]
                        ]
                    ]
                , div [ class "builder-panel" ]
                    [ h2 [ class "builder-panel-title" ] [ text "Stack summary" ]
                    , if totalCount == 0 then
                        p [ class "builder-empty-note" ] [ text "Select packages to see combined proof tiers, licenses, and scores." ]

                      else
                        div [ class "builder-summary-grid" ]
                            [ div [ class "builder-summary-item" ]
                                [ strong [] [ text (String.fromInt totalCount) ]
                                , span [] [ text (if totalCount == 1 then " package in stack" else " packages in stack") ]
                                ]
                            , div [ class "builder-summary-item" ]
                                [ strong [] [ text (String.fromInt provedCount ++ "/" ++ String.fromInt totalCount) ]
                                , span [] [ text "proved (machine-checked)" ]
                                ]
                            , div [ class "builder-summary-item" ]
                                [ strong [] [ text (String.fromInt licenseCount) ]
                                , span [] [ text (if licenseCount == 1 then " distinct license" else " distinct licenses") ]
                                ]
                            , div [ class "builder-summary-item" ]
                                [ strong [] [ text lowestScoreLabel ]
                                , span [] [ text "lowest score in stack (/100)" ]
                                ]
                            ]
                    ]
                , div [ class "builder-panel" ]
                    [ h2 [ class "builder-panel-title" ] [ text "Install snippets" ]
                    , div [ class "builder-tabs" ]
                        [ builderTabBtn model.builderTab "maraca" "maraca CLI"
                        , builderTabBtn model.builderTab "toml" "maraca.toml"
                        , builderTabBtn model.builderTab "cargo" "cargo-rattle"
                        , builderTabBtn model.builderTab "bazel" "Bazel bzlmod"
                        ]
                    , if List.isEmpty model.builderSelected then
                        p [ class "builder-empty-note" ]
                            [ text "Pick packages on the left and a ready-to-paste install snippet appears here." ]

                      else
                        div []
                            [ pre [ class "builder-output" ] [ text snippet ]
                            , button
                                [ class "builder-copy-btn"
                                , type_ "button"
                                , onClick (CopyInstall snippet)
                                ]
                                [ text (if model.copiedCmd == Just snippet then "Copied ✓" else "Copy to clipboard") ]
                            ]
                    ]
                ]
            ]
        ]


builderPickRow : List String -> SeedSummary -> Html Msg
builderPickRow selected s =
    let
        isSelected =
            List.member s.name selected
    in
    div [ class ("builder-pkg-row" ++ (if isSelected then " builder-pkg-row-selected" else "")) ]
        [ div [ class "builder-pkg-main" ]
            [ a [ class "pkg-name-lg", href ("/#/seeds/" ++ s.name), onClick (NavigateTo (SeedDetail s.name)) ]
                [ text s.name ]
            , span [ class "pkg-ver" ] [ text ("v" ++ s.latest_version) ]
            , proofInlineSummary s
            , scorePillSummary s.score s.scoreTenths s.grade
            , span [ class "meta-item", style "margin-left" "0.5rem" ] [ text s.license ]
            ]
        , p [ class "builder-pkg-desc" ] [ text s.description ]
        , button
            [ class ("builder-add-btn" ++ (if isSelected then " builder-add-btn-on" else ""))
            , type_ "button"
            , onClick (BuilderTogglePkg s.name)
            , title (if isSelected then "Remove from stack" else "Add to stack")
            ]
            [ text (if isSelected then "✓ Added" else "+ Add") ]
        ]


builderTabBtn : String -> String -> String -> Html Msg
builderTabBtn activeTab id label =
    button
        [ class ("tab-btn" ++ (if activeTab == id then " tab-btn-active" else ""))
        , type_ "button"
        , onClick (BuilderSelectTab id)
        ]
        [ text label ]


uniqueKeepOrderLocal : List String -> List String
uniqueKeepOrderLocal xs =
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


builderSnippetFor : String -> List String -> List SeedSummary -> String
builderSnippetFor tab selected selectedSeeds =
    let
        verOf name =
            List.head (List.filter (\s -> s.name == name) selectedSeeds)
                |> Maybe.map (\s -> s.latest_version)
                |> Maybe.withDefault "0.1.0"

        licenses =
            uniqueKeepOrderLocal
                (List.map (\s -> String.trim s.license)
                    (List.filter (\s -> not (String.isEmpty (String.trim s.license))) selectedSeeds)
                )

        licenseLine =
            if List.isEmpty licenses then
                ""

            else
                "\nallowed_licenses = [" ++ String.join ", " (List.map (\l -> "\"" ++ l ++ "\"") licenses) ++ "]"
    in
    case tab of
        "toml" ->
            "[dependencies]\n"
                ++ String.join "\n" (List.map (\name -> name ++ " = \"^" ++ verOf name ++ "\"") selected)
                ++ "\n\n[policy]\nlevel = \"used_functional\""
                ++ licenseLine
                ++ "\n"

        "cargo" ->
            String.join "\n" (List.map (\name -> "cargo-rattle add " ++ name ++ " --index maraca") selected)
                ++ "\n"

        "bazel" ->
            "# .bazelrc: common --registry=https://maraca.dev/bcr\n"
                ++ String.join "\n" (List.map (\name -> "bazel_dep(name = \"" ++ name ++ "\", version = \"" ++ verOf name ++ "\")") selected)
                ++ "\n"

        _ ->
            "maraca new my_app && cd my_app\n"
                ++ "maraca add "
                ++ String.join " " selected
                ++ "\nmaraca shake\n"



-- ACCOUNT & API TOKENS


accountView : Data -> Html Msg
accountView model =
    case model.currentUser of
        Nothing ->
            authPageView model

        Just user ->
            accountDashboardView model user


authPageView : Data -> Html Msg
authPageView model =
    let
        isReg =
            model.authTab == AuthRegister
    in
    div [ class "container account-page" ]
        [ div [ class "auth-grid" ]
            [ div [ class "auth-card" ]
                [ div [ class "auth-tabs" ]
                    [ button
                        [ type_ "button"
                        , class ("auth-tab" ++ (if not isReg then " auth-tab-active" else ""))
                        , onClick (SelectAuthTab AuthLogin)
                        ]
                        [ text "Sign In" ]
                    , button
                        [ type_ "button"
                        , class ("auth-tab" ++ (if isReg then " auth-tab-active" else ""))
                        , onClick (SelectAuthTab AuthRegister)
                        ]
                        [ text "Create Account" ]
                    ]
                , h1 [ class "auth-title" ]
                    [ text
                        (if isReg then
                            "Create a maraca.dev account"

                         else
                            "Sign in to maraca.dev"
                        )
                    ]
                , p [ class "auth-sub" ]
                    [ text "Generate scoped API tokens to publish formally verified Rattle seeds and AnTT roots." ]
                , case model.authError of
                    Just err ->
                        div [ class "auth-alert auth-alert-err" ] [ text err ]

                    Nothing ->
                        text ""
                , Html.form [ class "auth-form", onSubmit SubmitAuth ]
                    [ div [ class "form-group" ]
                        [ label [ class "form-label" ]
                            [ text
                                (if isReg then
                                    "Username (lowercase letters, digits, - or _)"

                                 else
                                    "Username or email"
                                )
                            ]
                        , input
                            [ class "form-input"
                            , type_ "text"
                            , placeholder (if isReg then "e.g. alice" else "alice or alice@example.com")
                            , value model.authUsername
                            , onInput AuthUsernameChanged
                            , required True
                            ]
                            []
                        ]
                    , if isReg then
                        div [ class "form-group" ]
                            [ label [ class "form-label" ] [ text "Email address" ]
                            , input
                                [ class "form-input"
                                , type_ "email"
                                , placeholder "alice@example.com"
                                , value model.authEmail
                                , onInput AuthEmailChanged
                                , required True
                                ]
                                []
                            ]

                      else
                        text ""
                    , div [ class "form-group" ]
                        [ label [ class "form-label" ]
                            [ text (if isReg then "Password (at least 8 characters)" else "Password") ]
                        , input
                            [ class "form-input"
                            , type_ "password"
                            , placeholder "••••••••"
                            , value model.authPassword
                            , onInput AuthPasswordChanged
                            , required True
                            ]
                            []
                        ]
                    , button
                        [ class "btn-primary-full auth-submit"
                        , type_ "submit"
                        , disabled model.authBusy
                        ]
                        [ text
                            (if model.authBusy then
                                "Working…"

                             else if isReg then
                                "Create Account & Continue"

                             else
                                "Sign In"
                            )
                        ]
                    ]
                ]
            , div [ class "auth-info-card" ]
                [ h2 [ class "auth-info-title" ] [ text "How publishing works" ]
                , ol [ class "auth-steps" ]
                    [ li []
                        [ strong [] [ text "Create an account" ]
                        , p [] [ text "Your account owns every seed name you publish — nobody else can overwrite your packages." ]
                        ]
                    , li []
                        [ strong [] [ text "Generate a scoped API token" ]
                        , p [] [ text "Create a revocable " , code [] [ text "mrc_..." ] , text " token per machine or CI pipeline. Only its SHA-256 hash is stored in SQLite." ]
                        ]
                    , li []
                        [ strong [] [ text "Authenticate the CLI & publish" ]
                        , pre [ class "auth-code" ]
                            [ text "maraca login --token mrc_...\nmaraca shake\nmaraca publish" ]
                        ]
                    ]
                ]
            ]
        ]


accountDashboardView : Data -> UserProfile -> Html Msg
accountDashboardView model user =
    div [ class "container account-page" ]
        [ div [ class "account-header-card" ]
            [ div [ class "account-identity" ]
                [ h1 [ class "account-username" ]
                    [ text ("@" ++ user.username)
                    , if user.is_admin then
                        span [ class "kind-pill kind-root", style "margin-left" "10px" ] [ text "admin" ]

                      else
                        text ""
                    ]
                , div [ class "account-meta" ]
                    [ text (user.email ++ " · " ++ String.fromInt (List.length user.seeds) ++ " published seed(s) · " ++ String.fromInt user.active_tokens ++ " active token(s)") ]
                ]
            , button
                [ class "btn-revoke"
                , type_ "button"
                , onClick ClickLogout
                ]
                [ text "Sign Out" ]
            ]
        , case model.createdToken of
            Just created ->
                div [ class "token-reveal-card" ]
                    [ div [ class "token-reveal-head" ]
                        [ span [ class "proof-inline proof-ok" ] [ text "New API Token Created" ]
                        , strong [] [ text (" " ++ created.name) ]
                        ]
                    , p [ class "token-reveal-warn" ]
                        [ text "Copy this token now — for your security, maraca.dev only stores its SHA-256 hash and will never show the full token again." ]
                    , copySnippet model.copiedCmd created.token
                    , p [ class "token-reveal-sub" ] [ text "Run this in your terminal to log in with maraca:" ]
                    , copySnippet model.copiedCmd ("maraca login --token " ++ created.token)
                    ]

            Nothing ->
                text ""
        , div [ class "account-grid" ]
            [ div [ class "panel-card" ]
                [ h2 [ class "panel-title" ] [ text "API Tokens" ]
                , p [ class "panel-sub" ]
                    [ text "Use scoped API tokens with "
                    , code [] [ text "maraca login" ]
                    , text " and "
                    , code [] [ text "maraca publish" ]
                    , text "."
                    ]
                , case model.tokenError of
                    Just err ->
                        div [ class "auth-alert auth-alert-err" ] [ text err ]

                    Nothing ->
                        text ""
                , Html.form [ class "token-create-row", onSubmit SubmitCreateToken ]
                    [ input
                        [ class "form-input"
                        , type_ "text"
                        , placeholder "Token label (e.g. laptop, nixos-dev, github-actions)"
                        , value model.newTokenName
                        , onInput NewTokenNameChanged
                        , required True
                        ]
                        []
                    , button
                        [ class "btn-gold-sm"
                        , type_ "submit"
                        , disabled model.tokenBusy
                        ]
                        [ text (if model.tokenBusy then "Creating…" else "Generate Token") ]
                    ]
                , if List.isEmpty model.apiTokens then
                    div [ class "empty-box" ] [ text "No API tokens yet. Generate one above to publish from the maraca CLI." ]

                  else
                    div [ class "tokens-table" ]
                        (List.map tokenRowView model.apiTokens)
                ]
            , div [ class "panel-card" ]
                [ h2 [ class "panel-title" ] [ text "Your Published Seeds" ]
                , if List.isEmpty user.seeds then
                    div [ class "empty-box" ]
                        [ text "You haven't published any seeds yet. Create a token, run "
                        , code [] [ text "maraca login" ]
                        , text ", then "
                        , code [] [ text "maraca publish" ]
                        , text "."
                        ]

                  else
                    ul [ class "owned-seeds-list" ]
                        (List.map
                            (\seedName ->
                                li [ class "owned-seed-row" ]
                                    [ a
                                        [ class "owned-seed-link"
                                        , href ("#/seeds/" ++ seedName)
                                        , onClick (NavigateTo (SeedDetail seedName))
                                        ]
                                        [ text seedName ]
                                    , button
                                        [ class "btn-revoke"
                                        , type_ "button"
                                        , disabled model.tokenBusy
                                        , onClick (ClickDeleteSeed seedName)
                                        ]
                                        [ text "Delete" ]
                                    ]
                            )
                            user.seeds
                        )
                ]
            ]
        ]


tokenRowView : ApiTokenInfo -> Html Msg
tokenRowView tok =
    let
        isRevoked =
            tok.revoked_at /= Nothing
    in
    div [ class ("token-row" ++ (if isRevoked then " token-row-revoked" else "")) ]
        [ div [ class "token-row-main" ]
            [ div [ class "token-row-top" ]
                [ strong [] [ text tok.name ]
                , code [ class "token-prefix" ] [ text (tok.token_prefix ++ "…") ]
                , span [ class "kind-pill kind-lib" ] [ text tok.scope ]
                , if isRevoked then
                    span [ class "proof-inline proof-warn" ] [ text "Revoked" ]

                  else
                    span [ class "proof-inline proof-ok" ] [ text "Active" ]
                ]
            , div [ class "token-row-meta" ]
                [ text
                    ("Created "
                        ++ shortTimestamp tok.created_at
                        ++ (case tok.last_used_at of
                                Just lu ->
                                    " · Last used " ++ shortTimestamp lu

                                Nothing ->
                                    " · Never used"
                           )
                    )
                ]
            ]
        , if isRevoked then
            text ""

          else
            button
                [ class "btn-revoke"
                , type_ "button"
                , onClick (ClickRevokeToken tok.id)
                ]
                [ text "Revoke" ]
        ]


transparencyLogView : Data -> Html Msg
transparencyLogView model =
    div [ class "container" ]
        [ div [ class "page-head" ]
            [ h1 [] [ text "Signed Transparency Log & Supply-Chain Security" ]
            , p [ class "page-sub" ]
                [ text "Every package publish, yank, and toolchain release on maraca.dev is recorded in an immutable append-only log committed into an RFC 6962 SHA-256 Merkle tree and signed with Ed25519." ]
            ]
        , case model.transparencyLog of
            Nothing ->
                div [ class "state-box" ] [ text "Loading signed checkpoint and transparency log entries…" ]

            Just logData ->
                let
                    cp =
                        logData.checkpoint
                in
                div []
                    [ div [ class "card", style "margin-bottom" "1.25rem", style "padding" "1.25rem" ]
                        [ div [ style "display" "flex", style "justify-content" "space-between", style "align-items" "center", style "flex-wrap" "wrap", style "gap" "0.75rem", style "margin-bottom" "0.75rem" ]
                            [ h2 [ style "margin" "0" ] [ text "Latest Signed Ed25519 Checkpoint" ]
                            , span [ class "proof-inline proof-ok" ]
                                [ text ("✓ " ++ String.fromInt cp.tree_size ++ " immutable entries · Key " ++ cp.key_id) ]
                            ]
                        , div [ style "display" "grid", style "grid-template-columns" "repeat(auto-fit, minmax(220px, 1fr))", style "gap" "0.75rem", style "font-size" "0.9rem", style "margin-bottom" "1rem" ]
                            [ div []
                                [ div [ style "color" "var(--muted)", style "font-size" "0.8rem" ] [ text "Origin" ]
                                , code [] [ text cp.origin ]
                                ]
                            , div []
                                [ div [ style "color" "var(--muted)", style "font-size" "0.8rem" ] [ text "RFC 6962 Merkle Root (SHA-256)" ]
                                , code [ title cp.root_hash ] [ text (shortHash cp.root_hash) ]
                                ]
                            , div []
                                [ div [ style "color" "var(--muted)", style "font-size" "0.8rem" ] [ text "Ed25519 Public Key" ]
                                , code [ title cp.public_key_hex ] [ text (shortHash cp.public_key_hex) ]
                                ]
                            , div []
                                [ div [ style "color" "var(--muted)", style "font-size" "0.8rem" ] [ text "Ed25519 Signature" ]
                                , code [ title cp.signature_hex ] [ text (shortHash cp.signature_hex) ]
                                ]
                            ]
                        , div [ style "margin-bottom" "0.75rem" ]
                            [ div [ style "font-size" "0.85rem", style "color" "var(--muted)", style "margin-bottom" "0.35rem" ]
                                [ text "Verify your lockfile's Ed25519 checkpoint and RFC 6962 Merkle inclusion proofs locally:" ]
                            , copySnippet model.copiedCmd "maraca verify-log"
                            ]
                        , div [ style "display" "flex", style "gap" "1rem", style "flex-wrap" "wrap", style "font-size" "0.85rem" ]
                            [ a [ href "/api/v1/log/checkpoint", target "_blank" ] [ text "Checkpoint JSON ↗" ]
                            , a [ href "/api/v1/log/entries?limit=50", target "_blank" ] [ text "Entries JSON ↗" ]
                            ]
                        ]
                    , div [ class "card", style "margin-bottom" "1.25rem", style "padding" "1.25rem" ]
                        [ h2 [ style "margin-top" "0", style "margin-bottom" "0.5rem" ] [ text "Secretless GitHub Actions OIDC & Release Cooldowns" ]
                        , p [ style "margin-top" "0", style "color" "var(--muted)", style "font-size" "0.92rem" ]
                            [ text "Publish from GitHub Actions with zero stored secrets using OIDC trusted publishing, and enforce a supply-chain cooldown window ("
                            , code [] [ text "cooldown_hours = 72" ]
                            , text ") in "
                            , code [] [ text "maraca.toml" ]
                            , text "."
                            ]
                        , div [ style "display" "grid", style "grid-template-columns" "repeat(auto-fit, minmax(280px, 1fr))", style "gap" "0.75rem" ]
                            [ div []
                                [ div [ style "font-size" "0.8rem", style "color" "var(--muted)", style "margin-bottom" "0.3rem" ] [ text "1. Link GitHub repo & generate OIDC workflow" ]
                                , copySnippet model.copiedCmd "maraca init --ci && maraca trust add my_seed --repo owner/repo"
                                ]
                            , div []
                                [ div [ style "font-size" "0.8rem", style "color" "var(--muted)", style "margin-bottom" "0.3rem" ] [ text "2. Enforce 72h supply-chain cooldown on add" ]
                                , copySnippet model.copiedCmd "maraca add my_seed --cooldown 72"
                                ]
                            ]
                        ]
                    , div [ class "card", style "padding" "1.25rem", style "overflow-x" "auto" ]
                        [ h2 [ style "margin-top" "0", style "margin-bottom" "0.75rem" ]
                            [ text ("Recent Log Entries (showing " ++ String.fromInt (List.length logData.entries) ++ " of " ++ String.fromInt logData.total ++ ")") ]
                        , table [ style "width" "100%", style "border-collapse" "collapse", style "font-size" "0.88rem" ]
                            [ thead []
                                [ tr [ style "text-align" "left", style "border-bottom" "1px solid var(--border)" ]
                                    [ th [ style "padding" "0.5rem 0.6rem" ] [ text "#" ]
                                    , th [ style "padding" "0.5rem 0.6rem" ] [ text "Event" ]
                                    , th [ style "padding" "0.5rem 0.6rem" ] [ text "Package / Target" ]
                                    , th [ style "padding" "0.5rem 0.6rem" ] [ text "Actor" ]
                                    , th [ style "padding" "0.5rem 0.6rem" ] [ text "Tarball SHA-256" ]
                                    , th [ style "padding" "0.5rem 0.6rem" ] [ text "Timestamp" ]
                                    , th [ style "padding" "0.5rem 0.6rem" ] [ text "Merkle Proof" ]
                                    ]
                                ]
                            , tbody []
                                (List.map
                                    (\e ->
                                        tr [ style "border-bottom" "1px solid var(--border)" ]
                                            [ td [ style "padding" "0.45rem 0.6rem" ] [ code [] [ text (String.fromInt e.seq) ] ]
                                            , td [ style "padding" "0.45rem 0.6rem" ]
                                                [ span
                                                    [ class
                                                        (if e.kind == "publish" then
                                                            "kind-pill kind-lib"

                                                         else if e.kind == "toolchain" then
                                                            "kind-pill kind-root"

                                                         else
                                                            "kind-pill kind-bin"
                                                        )
                                                    ]
                                                    [ text e.kind ]
                                                ]
                                            , td [ style "padding" "0.45rem 0.6rem" ]
                                                [ if e.kind == "publish" then
                                                    a [ href ("#/seeds/" ++ e.subject), onClick (NavigateTo (SeedDetail e.subject)) ]
                                                        [ text (e.subject ++ "@" ++ e.version) ]

                                                  else
                                                    text (e.subject ++ "@" ++ e.version)
                                                ]
                                            , td [ style "padding" "0.45rem 0.6rem" ] [ text e.actor ]
                                            , td [ style "padding" "0.45rem 0.6rem" ]
                                                [ code [ title e.sha256 ]
                                                    [ text
                                                        (if String.isEmpty e.sha256 then
                                                            "—"

                                                         else
                                                            shortHash e.sha256
                                                        )
                                                    ]
                                                ]
                                            , td [ style "padding" "0.45rem 0.6rem", style "white-space" "nowrap" ] [ text (shortTimestamp e.ts) ]
                                            , td [ style "padding" "0.45rem 0.6rem" ]
                                                [ a [ href ("/api/v1/log/entries/" ++ String.fromInt e.seq), target "_blank" ]
                                                    [ text "Proof ↗" ]
                                                ]
                                            ]
                                    )
                                    logData.entries
                                )
                            ]
                        ]
                    ]
        ]



