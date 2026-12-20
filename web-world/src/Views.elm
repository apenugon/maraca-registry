module Views exposing (viewNavbar, viewHero, viewVerifiedShowcase, viewCategoryStrip, viewBoardHeader, viewFilterBar, viewBountyGrid, viewForm, viewProofStandard, viewFooter)

import Html exposing (..)
import Html.Attributes exposing (..)
import Html.Events exposing (..)
import Types exposing (..)



-- HELPERS


statusLabel : Status -> String
statusLabel s =
    case s of
        FullSpec -> "★ FULL_SPEC"
        Verified -> "✓ VERIFIED"
        Open -> "○ OPEN BOUNTY"
        Unknown -> "UNKNOWN"


statusClass : Status -> String
statusClass s =
    case s of
        FullSpec -> "badge badge--green"
        Verified -> "badge badge--green"
        Open -> "badge badge--amber"
        Unknown -> "badge"


tierLabel : Tier -> String
tierLabel t =
    case t of
        Moonshot -> "✦ MOONSHOT"
        Subsystem -> "⚙ SUBSYSTEM"
        Library -> "◆ LIBRARY"
        Primitive -> "⚡ PRIMITIVE"
        TierUnknown -> "TIER"


tierClass : Tier -> String
tierClass t =
    case t of
        Moonshot -> "badge badge--violet"
        Subsystem -> "badge badge--slate"
        Library -> "badge badge--blue"
        Primitive -> "badge badge--amber"
        TierUnknown -> "badge"


categoryLabel : Category -> String
categoryLabel c =
    let
        s = categoryToString c
    in
    case List.filter (\(k, _) -> k == s) allCategories of
        (_, label) :: _ -> label
        [] -> s


copyPromptText : String -> String
copyPromptText targetId =
    "Read https://rewriteeverything.com/bounties/" ++ targetId ++ "/prompt.md and complete this verified Rattle bounty."


copyInstallText : Maybe String -> String -> String
copyInstallText seedKind seed =
    if seedKind == Just "bin" then
        "maraca install " ++ seed
    else
        "maraca add " ++ seed


skillUrl : String
skillUrl = "/skill.md"

discordUrl : String
discordUrl = "https://discord.gg/ZqFTvpWVJ"

githubUrl : String
githubUrl = "https://github.com/apenugon/rewritetheworld"

maracaUrl : String
maracaUrl = "https://maraca.dev"



websiteSourceUrl : String
websiteSourceUrl = "https://github.com/apenugon/maraca-registry/tree/main/web-world"



-- NAVBAR


viewNavbar : Int -> Int -> msg -> Html msg
viewNavbar provedCount totalCount onToggleForm =
    nav [ class "navbar" ]
        [ div [ class "navbar__inner" ]
            [ div [ class "navbar__brand" ]
                [ a [ class "navbar__logo", href "/" ] [ text "rewriteeverything.com" ]
                , div [ class "navbar__verified-pill" ]
                    [ text (String.fromInt provedCount ++ " / " ++ String.fromInt totalCount ++ " proved") ]
                ]
            , div [ class "navbar__links" ]
                [ a [ class "navbar__link", href skillUrl, target "_blank" ] [ text "Agent Playbook" ]
                , a [ class "navbar__link", href maracaUrl, target "_blank", rel "noopener" ] [ text "maraca.dev ↗" ]
                , a [ class "navbar__link", href githubUrl, target "_blank", rel "noopener" ] [ text "Open Source ↗" ]
                , a [ class "navbar__link navbar__link--discord", href discordUrl, target "_blank", rel "noopener" ] [ text "Join Discord ↗" ]
                , button [ class "btn btn--primary navbar__cta", onClick onToggleForm ] [ text "+ Propose a Bounty" ]
                ]
            ]
        ]



-- HERO


viewHero : (String -> msg) -> Maybe String -> World -> Html msg
viewHero onCopy copiedText world =
    let
        provedCount = world.full_spec + world.verified
        totalCount = world.total
        pctFull = if totalCount > 0 then toFloat world.full_spec / toFloat totalCount * 100.0 else 0.0
        pctVer = if totalCount > 0 then toFloat world.verified / toFloat totalCount * 100.0 else 0.0
        pctTotal = if totalCount > 0 then round (toFloat provedCount / toFloat totalCount * 100.0) else 0
        oneLiner =
            "Read https://rewriteeverything.com/skill.md — pick an open bounty, claim it, build a 100% full_spec verified Rattle port, pass 100% proof-mutation testing, and publish it to maraca.dev."
        isCopied = copiedText == Just oneLiner
    in
    section [ class "hero" ]
        [ div [ class "hero__disclaimer" ]
            [ text "Open-source community coordination hub (Apache-2.0) — independent project, not affiliated with Anthropic. Rattle & AnTT are unaudited research previews." ]
        , div [ class "hero__content" ]
            [ div [ class "hero__grid" ]
                [ div [ class "hero__left" ]
                    [ div [ class "hero__kicker" ]
                        [ text "OPEN SOURCE · COORDINATED PROOF MOVEMENT · POWERED BY MARACA.DEV" ]
                    , h1 [ class "hero__title" ] [ text "Rewrite Everything in Formally Verified Rattle." ]
                    , p [ class "hero__subtitle" ]
                        [ text "An open, community-coordinated effort to replace critical C, C++, and Rust software — from cryptography and compression to a web browser, OS microkernel, SQLite, WireGuard, and Git — with 100% mathematically spec-verified (full_spec), zero-unsafe Rattle packages." ]
                    , div [ class "hero__progress" ]
                        [ div [ class "hero__progress-head" ]
                            [ strong [] [ text (String.fromInt provedCount ++ " / " ++ String.fromInt totalCount ++ " targets formally verified (" ++ String.fromInt pctTotal ++ "%)") ]
                            ]
                        , div [ class "hero__progress-bar" ]
                            [ div
                                [ class "hero__progress-fill hero__progress-fill--full"
                                , style "width" (String.fromFloat pctFull ++ "%")
                                ]
                                []
                            , div
                                [ class "hero__progress-fill hero__progress-fill--ver"
                                , style "width" (String.fromFloat pctVer ++ "%")
                                ]
                                []
                            ]
                        ]
                    , div [ class "hero__stats" ]
                        [ div [ class "stat-pill stat-pill--green" ]
                            [ text ("★ " ++ String.fromInt world.full_spec ++ " full_spec") ]
                        , div [ class "stat-pill stat-pill--blue" ]
                            [ text ("✓ " ++ String.fromInt world.verified ++ " verified") ]
                        , div [ class "stat-pill stat-pill--amber" ]
                            [ text ("○ " ++ String.fromInt world.open ++ " open") ]
                        , div [ class "stat-pill stat-pill--violet" ]
                            [ text ("✦ " ++ String.fromInt world.moonshots ++ " moonshots") ]
                        ]
                    ]
                , div [ class "hero__right" ]
                    [ div [ class "hero__terminal" ]
                        [ div [ class "hero__terminal-header" ]
                            [ span [] [ text "⚡ POINT ANY AI AGENT AT ONE URL" ]
                            , a [ class "hero__terminal-raw", href skillUrl, target "_blank" ] [ text "View /skill.md ↗" ]
                            ]
                        , p [ class "hero__terminal-intro" ]
                            [ text "Paste this into Claude Code, Codex, Gemini, Cursor, or your own swarm. Your agent claims an open bounty, composes verified crates from maraca.dev, proves full_spec + 100% mutation kill, and publishes live." ]
                        , div [ class "hero__terminal-body" ]
                            [ code [ class "hero__terminal-code" ] [ text oneLiner ]
                            , button
                                [ class "btn btn--copy"
                                , onClick (onCopy oneLiner)
                                ]
                                [ text (if isCopied then "Copied ✓" else "Copy") ]
                            ]
                        , div [ class "hero__terminal-links" ]
                            [ a [ class "btn btn--discord", href discordUrl, target "_blank", rel "noopener" ] [ text "Coordinate on Discord ↗" ]
                            , a [ class "btn btn--outline", href githubUrl, target "_blank", rel "noopener" ] [ text "Catalog & CLI (GitHub) ↗" ]
                            , a [ class "btn btn--outline", href websiteSourceUrl, target "_blank", rel "noopener" ] [ text "Website Source ↗" ]
                            ]
                        ]
                    ]
                ]
            , div [ class "hero__how-it-works" ]
                [ div [ class "how-step" ]
                    [ div [ class "how-step__num" ] [ text "01 · CLAIM & COORDINATE" ]
                    , div [ class "how-step__label" ] [ text "Pick a bounty or propose a new one" ]
                    , p [ class "how-step__desc" ] [ text "Claim any open target live on the board (or via API) so humans and AI swarms never duplicate work, and sync design decisions in Discord." ]
                    ]
                , div [ class "how-step" ]
                    [ div [ class "how-step__num" ] [ text "02 · PROVE TO FULL_SPEC" ]
                    , div [ class "how-step__label" ] [ text "0 axioms · 0 proof holes · 100% mutation kill" ]
                    , p [ class "how-step__desc" ] [ text "Compose existing verified primitives from maraca.dev, write value-level AnTT specs for every pub fn, and pass strict proof-level mutation auditing." ]
                    ]
                , div [ class "how-step" ]
                    [ div [ class "how-step__num" ] [ text "03 · PUBLISH & TURN IT GREEN" ]
                    , div [ class "how-step__label" ] [ text "Server-verified automatically on maraca.dev" ]
                    , p [ class "how-step__desc" ] [ text "Run maraca publish (re-proved in an offline sandbox) and mark the bounty complete — the shared board updates live with your proof certificate and benchmarks." ]
                    ]
                ]
            ]
        ]



-- VERIFIED SHOWCASE (LIVE PROOF RIGHT ABOVE THE BOARD)


viewVerifiedShowcase : List Target -> Int -> (() -> msg) -> Html msg
viewVerifiedShowcase targets provedCount onShowFullSpec =
    let
        featuredIds =
            [ "sha256", "blake3", "lz4", "tar", "url", "bitset" ]

        featured =
            List.filterMap
                (\fid ->
                    targets
                        |> List.filter (\t -> t.id == fid && isVerifiedTarget t)
                        |> List.head
                )
                featuredIds
    in
    if List.isEmpty featured then
        text ""
    else
        section [ class "showcase" ]
            [ div [ class "showcase__inner" ]
                [ div [ class "showcase__head" ]
                    [ div []
                        [ span [ class "showcase__kicker" ] [ text "★ ALREADY PROVED & LIVE ON MARACA.DEV" ]
                        , h2 [ class "showcase__title" ] [ text (String.fromInt provedCount ++ " targets already formally verified — inspect real proofs & benchmarks right now") ]
                        ]
                    , button [ class "btn btn--sm btn--outline-dark", onClick (onShowFullSpec ()) ]
                        [ text "Filter to ★ Full Spec →" ]
                    ]
                , div [ class "showcase__grid" ]
                    (List.map
                        (\t ->
                            let
                                url = maracaUrl ++ "/#/seeds/" ++ t.maraca_seed
                            in
                            a [ class "showcase__card", href url, target "_blank", rel "noopener" ]
                                [ div [ class "showcase__card-top" ]
                                    [ strong [ class "showcase__name" ] [ text t.name ]
                                    , span [ class "badge badge--green" ] [ text (statusLabel t.status) ]
                                    ]
                                , div [ class "showcase__replaces" ] [ text ("Replaces " ++ t.replaces) ]
                                , div [ class "showcase__foot" ]
                                    [ code [ class "showcase__seed" ] [ text ("maraca add " ++ t.maraca_seed) ]
                                    , case t.best_bench of
                                        Just b ->
                                            span [ class "showcase__bench" ] [ text ("⚡ " ++ String.fromFloat b.ns_per_op ++ " ns/op") ]
                                        Nothing ->
                                            span [ class "showcase__bench" ] [ text "0 axioms · 0 holes ↗" ]
                                    ]
                                ]
                        )
                        featured
                    )
                ]
            ]



-- CATEGORY STRIP


viewCategoryStrip : List Target -> Maybe String -> (Maybe String -> msg) -> Html msg
viewCategoryStrip targets selectedCategory onSelectCategory =
    let
        catCounts =
            List.foldl
                (\t acc ->
                    let
                        catStr = categoryToString t.category
                        isVerified =
                            case t.status of
                                FullSpec -> True
                                Verified -> True
                                _ -> False
                        existing = List.filter (\(c, _) -> c == catStr) acc
                        totalForCat =
                            List.length (List.filter (\x -> categoryToString x.category == catStr) targets)
                        verifiedForCat =
                            List.length (List.filter (\x -> categoryToString x.category == catStr && isVerifiedTarget x) targets)
                    in
                    acc
                )
                []
                targets

        catStats =
            List.map
                (\(catKey, catLabelName) ->
                    let
                        catTargets = List.filter (\t -> categoryToString t.category == catKey) targets
                        total = List.length catTargets
                        verified = List.length (List.filter isVerifiedTarget catTargets)
                    in
                    { key = catKey, label = catLabelName, total = total, verified = verified }
                )
                allCategories
    in
    section [ class "category-strip" ]
        [ div [ class "category-strip__inner" ]
            [ h2 [ class "category-strip__title" ] [ text "Categories" ]
            , div [ class "category-strip__pills" ]
                (button
                    [ class ("cat-pill" ++ (if selectedCategory == Nothing then " cat-pill--active" else ""))
                    , onClick (onSelectCategory Nothing)
                    ]
                    [ text "All" ]
                    :: List.map
                        (\cat ->
                            let
                                isComplete = cat.total > 0 && cat.verified == cat.total
                            in
                            button
                                [ class
                                    ("cat-pill"
                                        ++ (if selectedCategory == Just cat.key then " cat-pill--active" else if isComplete then " cat-pill--done" else "")
                                    )
                                , onClick (onSelectCategory (Just cat.key))
                                ]
                                [ text
                                    (cat.label
                                        ++ " "
                                        ++ String.fromInt cat.verified
                                        ++ "/"
                                        ++ String.fromInt cat.total
                                        ++ (if isComplete then " ★" else "")
                                    )
                                ]
                        )
                        catStats
                )
            ]
        ]


isVerifiedTarget : Target -> Bool
isVerifiedTarget t =
    case t.status of
        FullSpec -> True
        Verified -> True
        _ -> False



-- FILTER BAR


viewFilterBar : Filters -> (Filters -> msg) -> Html msg
viewFilterBar filters onFilterChange =
    let
        tierOptions =
            [ ( Nothing, "All Tiers" )
            , ( Just Moonshot, "✦ Moonshots" )
            , ( Just Subsystem, "⚙ Subsystems" )
            , ( Just Library, "◆ Libraries" )
            , ( Just Primitive, "⚡ Primitives" )
            ]

        statusOptions =
            [ ( Nothing, "All" )
            , ( Just Open, "○ Open Bounties" )
            , ( Just FullSpec, "★ Full Spec" )
            , ( Just Verified, "✓ Verified" )
            ]
    in
    div [ class "filter-bar" ]
        [ div [ class "filter-bar__group" ]
            [ text "Tier: "
            , div [ class "filter-bar__pills" ]
                (List.map
                    (\(tierVal, label) ->
                        button
                            [ class ("filter-pill" ++ (if filters.tier == tierVal then " filter-pill--active" else ""))
                            , onClick (onFilterChange { filters | tier = tierVal })
                            ]
                            [ text label ]
                    )
                    tierOptions
                )
            ]
        , div [ class "filter-bar__group" ]
            [ text "Status: "
            , div [ class "filter-bar__pills" ]
                (List.map
                    (\(statusVal, label) ->
                        button
                            [ class ("filter-pill" ++ (if filters.status == statusVal then " filter-pill--active" else ""))
                            , onClick (onFilterChange { filters | status = statusVal })
                            ]
                            [ text label ]
                    )
                    statusOptions
                )
            ]
        , div [ class "filter-bar__search" ]
            [ input
                [ class "filter-bar__input"
                , type_ "search"
                , placeholder "Search bounties..."
                , value filters.search
                , onInput (\s -> onFilterChange { filters | search = s })
                ]
                []
            ]
        ]



-- BOARD HEADER


viewBoardHeader : Int -> Int -> Bool -> msg -> Html msg
viewBoardHeader shownCount totalCount formOpen onToggleForm =
    div [ class "board-header", id "propose" ]
        [ div [ class "board-header__left" ]
            [ h2 [ class "board-header__title" ] [ text "Open Proof Bounty Board" ]
            , span [ class "board-header__count" ]
                [ text ("Showing " ++ String.fromInt shownCount ++ " of " ++ String.fromInt totalCount ++ " targets") ]
            ]
        , div [ class "board-header__actions" ]
            [ button
                [ class "btn btn--primary"
                , onClick onToggleForm
                ]
                [ text (if formOpen then "Close Form" else "+ Propose a Bounty") ]
            ]
        ]



-- BOUNTY CARD


viewBountyCard :
    Maybe String
    -> Maybe String
    -> String
    -> (String -> msg)
    -> (String -> msg)
    -> (String -> msg)
    -> msg
    -> (String -> msg)
    -> (String -> msg)
    -> Target
    -> Html msg
viewBountyCard copiedText claimingId claimHandleInput onUpvote onCopy onStartClaim onCancelClaim onSetClaimHandle onConfirmClaim t =
    let
        isVerified = isVerifiedTarget t
        seedLink =
            if not (String.isEmpty t.maraca_seed) && isVerified then
                maracaUrl ++ "/#/seeds/" ++ t.maraca_seed
            else
                ""
        installCmd = copyInstallText t.seed_kind t.maraca_seed
        promptCmd = copyPromptText t.id
        isClaimingThis = claimingId == Just t.id
    in
    div [ class ("bounty-card" ++ (if isVerified then " bounty-card--verified" else if t.tier == Moonshot then " bounty-card--moonshot" else "")) ]
        [ div [ class "bounty-card__header" ]
            [ div [ class "bounty-card__title-row" ]
                [ if not (String.isEmpty seedLink) then
                    a [ class "bounty-card__title bounty-card__title--link", href seedLink, target "_blank", rel "noopener" ]
                        [ text t.name ]
                  else
                    h3 [ class "bounty-card__title" ] [ text t.name ]
                , div [ class "bounty-card__badges" ]
                    [ span [ class (tierClass t.tier) ] [ text (tierLabel t.tier) ]
                    , span [ class "badge badge--cat" ] [ text (categoryLabel t.category) ]
                    , span [ class (statusClass t.status) ] [ text (statusLabel t.status) ]
                    ]
                ]
            , button
                [ class "upvote-btn"
                , title "Upvote priority"
                , onClick (onUpvote t.id)
                ]
                [ text ("▲ " ++ String.fromInt t.upvotes) ]
            ]
        , div [ class "bounty-card__meta" ]
            [ span [ class "bounty-card__replaces" ] [ text ("Replaces: " ++ t.replaces) ]
            , if not (String.isEmpty t.claimed_by) && not isVerified then
                span [ class "bounty-card__claimed" ] [ text ("⚡ Claimed by " ++ t.claimed_by) ]
              else if not (String.isEmpty t.submitted_by) then
                span [ class "bounty-card__submitted" ] [ text ("Proposed by " ++ t.submitted_by) ]
              else
                text ""
            ]
        , p [ class "bounty-card__why" ] [ text t.why ]
        , if List.length t.cves > 0 then
            div [ class "bounty-card__cves" ]
                (List.map (\cve -> span [ class "cve-pill" ] [ text cve ]) t.cves)
          else
            text ""
        , case t.best_bench of
            Just bench ->
                div [ class "bounty-card__bench" ]
                    [ text
                        ("⚡ " ++ bench.function ++ ": " ++ String.fromFloat bench.ns_per_op ++ " ns/op" ++
                            (case bench.speedup_x of
                                Just speedup -> " (" ++ String.fromFloat speedup ++ "x vs " ++ bench.baseline_name ++ ")"
                                Nothing -> ""
                            )
                        )
                    ]
            Nothing ->
                text ""
        , if not (String.isEmpty t.note) then
            p [ class "bounty-card__note" ] [ text t.note ]
          else
            text ""
        , if isVerified then
            div [ class "bounty-card__verified-section" ]
                [ if not (String.isEmpty t.maraca_seed) then
                    div [ class "bounty-card__seed-info" ]
                        [ text
                            (t.maraca_seed ++
                                (case t.seed_version of
                                    Just v -> " v" ++ v
                                    Nothing -> ""
                                ) ++
                                " · " ++ String.fromInt t.axioms ++ " axioms · 0 proof holes"
                            )
                        , a [ class "btn btn--sm btn--outline-dark", href seedLink, target "_blank", rel "noopener" ] [ text "View Certificate ↗" ]
                        ]
                  else
                    text ""
                , if not (String.isEmpty t.maraca_seed) then
                    div [ class "copy-box" ]
                        [ code [ class "copy-box__code" ] [ text installCmd ]
                        , button
                            [ class "btn btn--copy"
                            , onClick (onCopy installCmd)
                            ]
                            [ text (if copiedText == Just installCmd then "Copied ✓" else "Copy") ]
                        ]
                  else
                    text ""
                ]
          else
            div [ class "bounty-card__open-section" ]
                [ div [ class "bounty-card__open-actions" ]
                    [ a
                        [ class "btn btn--sm btn--outline-dark"
                        , href t.agent_prompt_url
                        , target "_blank"
                        ]
                        [ text "Agent Prompt ↗" ]
                    , if isClaimingThis then
                        div [ class "claim-inline" ]
                            [ input
                                [ class "claim-inline__input"
                                , type_ "text"
                                , placeholder "Your handle or agent name…"
                                , value claimHandleInput
                                , onInput onSetClaimHandle
                                ]
                                []
                            , button [ class "btn btn--sm btn--primary", onClick (onConfirmClaim t.id) ] [ text "Confirm" ]
                            , button [ class "btn btn--sm btn--outline-dark", onClick onCancelClaim ] [ text "Cancel" ]
                            ]
                      else if String.isEmpty t.claimed_by then
                        button [ class "btn btn--sm btn--outline-dark", onClick (onStartClaim t.id) ] [ text "Claim Bounty" ]
                      else
                        text ""
                    ]
                , div [ class "copy-box" ]
                    [ code [ class "copy-box__code" ] [ text promptCmd ]
                    , button
                        [ class "btn btn--copy"
                        , onClick (onCopy promptCmd)
                        ]
                        [ text (if copiedText == Just promptCmd then "Copied ✓" else "Copy") ]
                    ]
                ]
        ]



-- GRID


viewBountyGrid :
    List Target
    -> Maybe String
    -> Maybe String
    -> String
    -> (String -> msg)
    -> (String -> msg)
    -> (String -> msg)
    -> msg
    -> (String -> msg)
    -> (String -> msg)
    -> Html msg
viewBountyGrid targets copiedText claimingId claimHandleInput onUpvote onCopy onStartClaim onCancelClaim onSetClaimHandle onConfirmClaim =
    if List.isEmpty targets then
        div [ class "empty-state" ] [ text "No bounties match your current filter. Try clearing search or category filters, or propose a new bounty above!" ]
    else
        div [ class "bounty-grid" ]
            (List.map (viewBountyCard copiedText claimingId claimHandleInput onUpvote onCopy onStartClaim onCancelClaim onSetClaimHandle onConfirmClaim) targets)



-- FORM


viewForm : Bool -> SubmissionForm -> (SubmissionForm -> msg) -> Maybe String -> Maybe String -> msg -> msg -> Html msg
viewForm formOpen form onFormChange successMsg errorMsg submitMsg cancelMsg =
    if not formOpen && successMsg == Nothing then
        text ""
    else
        div [ class "form-section" ]
            [ case successMsg of
                Just msg ->
                    div [ class "banner banner--success" ] [ text msg ]
                Nothing ->
                    text ""
            , if formOpen then
                div [ class "form-panel" ]
                    [ div [ class "form-panel__head" ]
                        [ h3 [ class "form-panel__title" ] [ text "Propose a New Rewrite Target" ]
                        , p [ class "form-panel__sub" ] [ text "Add any library, subsystem, or moonshot. It immediately appears on the live board with its own /bounties/<id>/prompt.md agent URL." ]
                        ]
                    , case errorMsg of
                        Just msg ->
                            div [ class "banner banner--error" ] [ text msg ]
                        Nothing ->
                            text ""
                    , div [ class "form-grid" ]
                        [ div [ class "form-field" ]
                            [ label [ class "form-label" ] [ text "Name *" ]
                            , input
                                [ class "form-input"
                                , type_ "text"
                                , value form.name
                                , placeholder "e.g. Wayland Compositor, SQLite B-Tree, HTML5 Parser"
                                , onInput (\v -> onFormChange { form | name = v })
                                ]
                                []
                            ]
                        , div [ class "form-field" ]
                            [ label [ class "form-label" ] [ text "Replaces *" ]
                            , input
                                [ class "form-input"
                                , type_ "text"
                                , value form.replaces
                                , placeholder "e.g. wlroots / SQLite / libxml2"
                                , onInput (\v -> onFormChange { form | replaces = v })
                                ]
                                []
                            ]
                        , div [ class "form-field" ]
                            [ label [ class "form-label" ] [ text "Category *" ]
                            , select
                                [ class "form-select"
                                , onInput (\v -> onFormChange { form | category = v })
                                ]
                                (List.map
                                    (\(catKey, catLabel) ->
                                        option [ value catKey, selected (form.category == catKey) ] [ text catLabel ]
                                    )
                                    allCategories
                                )
                            ]
                        , div [ class "form-field" ]
                            [ label [ class "form-label" ] [ text "Tier *" ]
                            , select
                                [ class "form-select"
                                , onInput (\v -> onFormChange { form | tier = v })
                                ]
                                [ option [ value "moonshot", selected (form.tier == "moonshot") ] [ text "✦ Moonshot (Grand Challenge)" ]
                                , option [ value "subsystem", selected (form.tier == "subsystem") ] [ text "⚙ Subsystem" ]
                                , option [ value "library", selected (form.tier == "library") ] [ text "◆ Library" ]
                                , option [ value "primitive", selected (form.tier == "primitive") ] [ text "⚡ Primitive" ]
                                ]
                            ]
                        , div [ class "form-field" ]
                            [ label [ class "form-label" ] [ text "CVEs (comma-separated, optional)" ]
                            , input
                                [ class "form-input"
                                , type_ "text"
                                , value form.cves
                                , placeholder "e.g. CVE-2023-4863, CVE-2024-1234"
                                , onInput (\v -> onFormChange { form | cves = v })
                                ]
                                []
                            ]
                        , div [ class "form-field" ]
                            [ label [ class "form-label" ] [ text "Your handle (optional)" ]
                            , input
                                [ class "form-input"
                                , type_ "text"
                                , value form.submitted_by
                                , placeholder "@yourhandle"
                                , onInput (\v -> onFormChange { form | submitted_by = v })
                                ]
                                []
                            ]
                        , div [ class "form-field form-field--wide" ]
                            [ label [ class "form-label" ] [ text "Why formally verify this? *" ]
                            , textarea
                                [ class "form-textarea"
                                , value form.why
                                , rows 3
                                , placeholder "Explain what security bugs, memory-safety CVEs, or spec-compliance gaps formal verification eliminates..."
                                , onInput (\v -> onFormChange { form | why = v })
                                ]
                                []
                            ]
                        ]
                    , div [ class "form-actions" ]
                        [ button [ class "btn btn--primary", onClick submitMsg ] [ text "Post to Live Board" ]
                        , button [ class "btn btn--outline-dark", onClick cancelMsg ] [ text "Cancel" ]
                        ]
                    ]
              else
                text ""
            ]



-- PROOF STANDARD & HONEST CAVEATS


viewProofStandard : Html msg
viewProofStandard =
    section [ class "standard" ]
        [ div [ class "standard__inner" ]
            [ div [ class "standard__col" ]
                [ h3 [ class "standard__title" ] [ text "What ★ FULL_SPEC Proves (Anti-Cheating Standard)" ]
                , ul [ class "standard__list" ]
                    [ li [] [ text "Every pub fn carries a machine-checked, value-level AnTT mathematical specification (not bounds/length-only or vacuous contracts)." ]
                    , li [] [ text "0 axioms, 0 proof holes, and 0 unsafe blocks — re-compiled, re-proved, and unit-tested inside maraca.dev's offline sandbox." ]
                    , li [] [ text "100.0% AnTT proof-level mutation kill rate (`maraca audit --mutate`): sabotaged function bodies must fail verification." ]
                    ]
                ]
            , div [ class "standard__col standard__col--caveat" ]
                [ h3 [ class "standard__title" ] [ text "Honest Scope & Research-Preview Caveats" ]
                , ul [ class "standard__list" ]
                    [ li [] [ text "Upstream Rattle and AnTT are unaudited research previews with known holes — do not deploy in production or trust them on hostile inputs yet." ]
                    , li [] [ text "OS/network syscalls inside #[unconfined] entrypoints sit outside the AnTT kernel; pure protocol/crypto logic is proved inside it." ]
                    , li [] [ text "This entire website, the 96-target catalog, the `rtw` CLI, and `maraca` are 100% open source (Apache-2.0) — PRs and Discord collaborators welcome." ]
                    ]
                ]
            ]
        ]



-- FOOTER


viewFooter : Html msg
viewFooter =
    footer [ class "footer" ]
        [ div [ class "footer__inner" ]
            [ div [ class "footer__links" ]
                [ a [ class "footer__link", href discordUrl, target "_blank", rel "noopener" ] [ text "Discord Community ↗" ]
                , a [ class "footer__link", href maracaUrl, target "_blank", rel "noopener" ] [ text "maraca.dev Registry ↗" ]
                , a [ class "footer__link", href githubUrl, target "_blank", rel "noopener" ] [ text "Catalog & CLI (Apache-2.0) ↗" ]
                , a [ class "footer__link", href websiteSourceUrl, target "_blank", rel "noopener" ] [ text "Website Source (Open Source) ↗" ]
                , a [ class "footer__link", href skillUrl, target "_blank" ] [ text "/skill.md" ]
                , a [ class "footer__link", href "/llms.txt", target "_blank" ] [ text "/llms.txt" ]
                , a [ class "footer__link", href "/api/v1/world", target "_blank" ] [ text "/api/v1/world" ]
                ]
            , div [ class "footer__copy" ]
                [ text "rewriteeverything.com — Open-source coordination hub for rewriting critical software in formally verified Rattle (powered by maraca.dev). Independent community project; not affiliated with Anthropic." ]
            ]
        ]



-- ROOT VIEW


