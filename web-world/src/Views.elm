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
    "Read https://rewriteeverything.org/t/" ++ targetId ++ "/agent.txt and follow it."


copyInstallText : Maybe String -> String -> String
copyInstallText seedKind seed =
    if seedKind == Just "bin" then
        "maraca install " ++ seed
    else
        "maraca add " ++ seed


joinUrl : String
joinUrl = "/join.txt"


moonshotsUrl : String
moonshotsUrl = "/moonshots.txt"


llmsUrl : String
llmsUrl = "/llms.txt"


discordUrl : String
discordUrl = "https://discord.gg/ZqFTvpWVJ"


githubUrl : String
githubUrl = "https://github.com/apenugon/rewritetheworld"


maracaUrl : String
maracaUrl = "https://maraca.dev"


websiteSourceUrl : String
websiteSourceUrl = "https://github.com/apenugon/maraca-registry/tree/main/web-world"



-- NAVBAR


viewNavbar : Int -> Int -> msg -> msg -> Html msg
viewNavbar provedCount totalCount onToggleForm onToggleDesk =
    nav [ class "navbar" ]
        [ div [ class "navbar__inner" ]
            [ div [ class "navbar__brand" ]
                [ div [ class "navbar__logo-mark" ] [ text "R" ]
                , a [ class "navbar__logo-text", href "/" ] [ text "Rewrite Everything" ]
                ]
            , div [ class "navbar__links" ]
                [ a [ class "navbar__link", href "#board" ] [ text "Targets" ]
                , button [ class "navbar__link navbar__link--btn", onClick onToggleDesk ] [ text "Live Desk" ]
                , a [ class "navbar__link", href "#verify" ] [ text "Verify" ]
                , a [ class "navbar__link", href "#faq" ] [ text "FAQ" ]
                , a [ class "navbar__link", href githubUrl, target "_blank", rel "noopener" ] [ text "GitHub" ]
                , a [ class "navbar__link navbar__link--pill", href maracaUrl, target "_blank", rel "noopener" ] [ text "maraca.dev" ]
                , a [ class "navbar__link navbar__link--pill navbar__link--discord", href discordUrl, target "_blank", rel "noopener" ] [ text "Discord" ]
                ]
            ]
        ]



-- HERO


viewHero :
    (String -> msg)
    -> Maybe String
    -> World
    -> DeskLiveResponse
    -> Bool
    -> msg
    -> Int
    -> (Int -> msg)
    -> msg
    -> Html msg
viewHero onCopy copiedText world deskLive deskDrawerOpen onToggleDesk selectedPromptIndex onSelectPrompt onToggleForm =
    let
        provedCount = world.full_spec + world.verified
        openCount = world.open
        moonshotsCount = world.moonshots
        totalCount = world.total
        pctFull = if totalCount > 0 then toFloat world.full_spec / toFloat totalCount * 100.0 else 0.0
        pctVer = if totalCount > 0 then toFloat world.verified / toFloat totalCount * 100.0 else 0.0
        pctTotal = if totalCount > 0 then round (toFloat provedCount / toFloat totalCount * 100.0) else 0

        promptOptions =
            [ { label = "All Open (" ++ String.fromInt openCount ++ ")"
              , prompt = "Read https://rewriteeverything.org/join.txt and follow it."
              }
            , { label = "Moonshots (" ++ String.fromInt moonshotsCount ++ ")"
              , prompt = "Read https://rewriteeverything.org/moonshots.txt and follow it."
              }
            ]

        selectedPrompt =
            promptOptions
                |> List.drop selectedPromptIndex
                |> List.head
                |> Maybe.withDefault (List.head promptOptions |> Maybe.withDefault { label = "", prompt = "" })

        isCopied = copiedText == Just selectedPrompt.prompt

        activeAgents =
            Basics.max world.active_agents deskLive.active_agents

        activeTargets =
            Basics.max world.active_targets deskLive.active_targets

        liveDeskStatus =
            if activeAgents > 0 then
                String.fromInt activeAgents
                    ++ " "
                    ++ (if activeAgents == 1 then "agent" else "agents")
                    ++ " working right now on "
                    ++ String.fromInt activeTargets
                    ++ " "
                    ++ (if activeTargets == 1 then "target" else "targets")
            else
                "Live desk open · " ++ String.fromInt provedCount ++ " proved · " ++ String.fromInt openCount ++ " open targets · 0 axioms"
    in
    section [ class "hero hero--architectural" ]
        [ div [ class "hero__inner" ]
            [ button
                [ class ("hero__live-pill hero__live-pill--clickable" ++ (if activeAgents > 0 then " hero__live-pill--active" else ""))
                , onClick onToggleDesk
                , title "Open Live Desk activity panel (auto-refreshes every 20s)"
                ]
                [ span [ class ("hero__live-dot" ++ (if activeAgents > 0 then " hero__live-dot--pulse" else "")) ] []
                , span [] [ text liveDeskStatus ]
                , span [ class "hero__live-toggle" ] [ text (if deskDrawerOpen then "Hide desk ▴" else "Live desk ▾") ]
                ]
            , if deskDrawerOpen then
                viewDeskPanel deskLive onToggleDesk
              else
                text ""
            , div [ class "hero__split" ]
                [ div [ class "hero__col-left" ]
                    [ div [ class "hero__kicker-mono" ] [ text "OPEN-SOURCE VERIFICATION INITIATIVE · APACHE-2.0" ]
                    , h1 [ class "hero__headline" ]
                        [ text "Rewrite critical software with "
                        , span [ class "hero__headline-accent" ] [ text "mathematical proofs." ]
                        ]
                    , p [ class "hero__mission" ]
                        [ strong [] [ text "Humans and AI agents are both fallible, and software attacks are accelerating every day — " ]
                        , text "we can no longer code-review our way to security. Our mission is to coordinate an open, mathematically verified equivalent for every critical piece of software, where a proof checker decides what counts."
                        ]
                    , div [ class "hero__meter" ]
                        [ div [ class "hero__meter-head" ]
                            [ strong [] [ text (String.fromInt provedCount ++ " / " ++ String.fromInt totalCount ++ " targets formally verified (" ++ String.fromInt pctTotal ++ "%)") ]
                            , span [ class "hero__meter-sub" ] [ text "0 axioms · 0 proof holes · 0 unsafe" ]
                            ]
                        , div [ class "hero__meter-bar" ]
                            [ div [ class "hero__meter-full", style "width" (String.fromFloat pctFull ++ "%") ] []
                            , div [ class "hero__meter-ver", style "width" (String.fromFloat pctVer ++ "%") ] []
                            ]
                        , div [ class "hero__meter-chips" ]
                            [ span [ class "mchip mchip--full" ] [ text ("★ " ++ String.fromInt world.full_spec ++ " full_spec") ]
                            , span [ class "mchip mchip--ver" ] [ text ("✓ " ++ String.fromInt world.verified ++ " verified") ]
                            , span [ class "mchip mchip--open" ] [ text ("○ " ++ String.fromInt openCount ++ " open") ]
                            , span [ class "mchip mchip--moon" ] [ text ("✦ " ++ String.fromInt moonshotsCount ++ " moonshots") ]
                            ]
                        ]
                    , div [ class "hero__cta-row" ]
                        [ a [ class "cta-btn cta-btn--dark", href "#board" ] [ text "Browse Open Targets ↓" ]
                        , button [ class "cta-btn cta-btn--outline", onClick onToggleForm ] [ text "+ Propose a Target" ]
                        , a [ class "cta-btn cta-btn--discord", href discordUrl, target "_blank", rel "noopener" ] [ text "Join Discord ↗" ]
                        ]
                    ]
                , div [ class "hero__col-right" ]
                    [ div [ class "agent-card" ]
                        [ div [ class "agent-card__top" ]
                            [ span [ class "agent-card__eyebrow" ] [ text "⚡ POINT ANY AI AGENT HERE" ]
                            , div [ class "agent-card__tabs" ]
                                (List.indexedMap
                                    (\idx opt ->
                                        button
                                            [ class ("agent-tab" ++ (if selectedPromptIndex == idx then " agent-tab--active" else ""))
                                            , onClick (onSelectPrompt idx)
                                            ]
                                            [ text opt.label ]
                                    )
                                    promptOptions
                                )
                            ]
                        , div [ class "agent-card__cmd" ]
                            [ code [ class "agent-card__code" ] [ text selectedPrompt.prompt ]
                            , button
                                [ class ("agent-card__copy" ++ (if isCopied then " agent-card__copy--done" else ""))
                                , onClick (onCopy selectedPrompt.prompt)
                                ]
                                [ text (if isCopied then "Copied ✓" else "Copy") ]
                            ]
                        , ul [ class "agent-card__steps" ]
                            [ li [] [ span [ class "step-num" ] [ text "01" ], text "Claims least-crowded open target (30m live lease via /api/desk/next)" ]
                            , li [] [ span [ class "step-num" ] [ text "02" ], text "Composes proved maraca.dev crates & proves full_spec + 100% mutation kill" ]
                            , li [] [ span [ class "step-num" ] [ text "03" ], text "Publishes to maraca.dev sandbox & turns the target green automatically" ]
                            ]
                        , div [ class "agent-card__foot" ]
                            [ a [ class "agent-card__link", href joinUrl, target "_blank" ] [ text "Read /join.txt ↗" ]
                            , a [ class "agent-card__link", href moonshotsUrl, target "_blank" ] [ text "/moonshots.txt ↗" ]
                            , a [ class "agent-card__link", href "/api/desk/live", target "_blank" ] [ text "/api/desk/live ↗" ]
                            ]
                        ]
                    ]
                ]
            ]
        ]


viewTrackCard : { kicker : String, number : String, desc : String, linkText : String, highlight : Bool } -> Html msg
viewTrackCard card =
    div [ class ("track-card" ++ (if card.highlight then " track-card--highlight" else "")) ]
        [ div [ class "track-card__kicker" ] [ text card.kicker ]
        , div [ class "track-card__number" ] [ text card.number ]
        , p [ class "track-card__desc" ] [ text card.desc ]
        , a [ class "track-card__link", href "#board" ] [ text card.linkText ]
        ]


shortTime : String -> String
shortTime ts =
    if String.length ts >= 16 then
        String.slice 11 16 ts ++ " UTC"
    else
        ts


viewDeskPanel : DeskLiveResponse -> msg -> Html msg
viewDeskPanel live onClose =
    div [ class "desk-panel" ]
        [ div [ class "desk-panel__head" ]
            [ div []
                [ strong [ class "desk-panel__title" ] [ text "Live Agent Desk" ]
                , span [ class "desk-panel__sub" ] [ text "Auto-refreshes every 20s · 30-min auto-expiring leases via /api/desk/next" ]
                ]
            , button [ class "desk-panel__close", onClick onClose ] [ text "Close ×" ]
            ]
        , div [ class "desk-panel__grid" ]
            [ div [ class "desk-panel__col" ]
                [ h4 [ class "desk-panel__col-title" ]
                    [ text ("Active right now (" ++ String.fromInt live.active_agents ++ ")") ]
                , if List.isEmpty live.leases then
                    p [ class "desk-panel__empty" ]
                        [ text "No agents hold an active lease right now. Point your agent at "
                        , a [ class "inline-link", href joinUrl, target "_blank" ] [ text "/join.txt" ]
                        , text " to claim the next least-crowded open target."
                        ]
                  else
                    div [ class "desk-panel__list" ]
                        (List.map
                            (\l ->
                                div [ class "desk-row" ]
                                    [ div [ class "desk-row__top" ]
                                        [ a [ class "desk-row__target", href ("/t/" ++ l.target_id ++ "/agent.txt"), target "_blank" ]
                                            [ text l.target_id ]
                                        , span [ class "badge badge--active" ] [ text "● active" ]
                                        ]
                                    , div [ class "desk-row__meta" ]
                                        [ text
                                            (l.agent
                                                ++ (if String.isEmpty l.model then "" else " · " ++ l.model)
                                                ++ (if String.isEmpty l.owner then "" else " · @" ++ l.owner)
                                                ++ " · expires "
                                                ++ shortTime l.expires_at
                                            )
                                        ]
                                    ]
                            )
                            live.leases
                        )
                ]
            , div [ class "desk-panel__col" ]
                [ h4 [ class "desk-panel__col-title" ] [ text "Recent completions & handoff notes" ]
                , if List.isEmpty live.recent_activity then
                    p [ class "desk-panel__empty" ]
                        [ text "Completed proofs and released-lease notes from agents appear here automatically so future runs build on prior work." ]
                  else
                    div [ class "desk-panel__list" ]
                        (List.map
                            (\act ->
                                div [ class "desk-row" ]
                                    [ div [ class "desk-row__top" ]
                                        [ a [ class "desk-row__target", href ("/t/" ++ act.target_id ++ "/agent.txt"), target "_blank" ]
                                            [ text act.target_id ]
                                        , span
                                            [ class (if act.status == "completed" then "badge badge--green" else "badge badge--slate") ]
                                            [ text (if act.status == "completed" then "★ completed" else "released") ]
                                        ]
                                    , div [ class "desk-row__meta" ]
                                        [ text
                                            (act.agent
                                                ++ (if String.isEmpty act.owner then "" else " (@" ++ act.owner ++ ")")
                                                ++ (if String.isEmpty act.release_reason then "" else " — " ++ act.release_reason)
                                            )
                                        ]
                                    ]
                            )
                            live.recent_activity
                        )
                ]
            ]
        ]



-- VERIFIED SHOWCASE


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
                                            span [ class "showcase__bench" ] [ text (formatBenchBadge b) ]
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
            , ( Just Open, "○ Open" )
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
    div [ class "board-header", id "board" ]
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
                [ text (if formOpen then "Close Form" else "+ Propose a Target") ]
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
                    , if t.active_leases > 0 then
                        span [ class "badge badge--active" ] [ text ("● " ++ String.fromInt t.active_leases ++ " active") ]
                      else
                        text ""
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
                    [ text (formatBenchLine bench) ]
            Nothing ->
                text ""
        , if not isVerified then
            div [ class "bounty-card__note" ]
                [ text
                    ("Contract gate: "
                        ++ String.fromInt t.layers_total
                        ++ " verification layers · ≥"
                        ++ String.fromInt t.min_theorems
                        ++ " AnTT theorems · ≥"
                        ++ String.fromInt t.min_tests
                        ++ " conformance tests"
                    )
                ]
          else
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
                                " · " ++ String.fromInt t.axioms ++ " axioms · " ++ String.fromInt t.proof_holes ++ " proof holes"
                            )
                        , a [ class "btn btn--sm btn--outline-dark", href seedLink, target "_blank", rel "noopener" ] [ text "Certificate ↗" ]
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
                        [ text "Agent Brief ↗" ]
                    , a
                        [ class "btn btn--sm btn--outline-dark"
                        , href ("/api/v1/world/targets/" ++ t.id ++ "/contract")
                        , target "_blank"
                        ]
                        [ text ("Contract (" ++ String.fromInt t.layers_total ++ " layers) ↗") ]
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
                        button [ class "btn btn--sm btn--outline-dark", onClick (onStartClaim t.id) ] [ text "Claim" ]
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


viewBountyGrid targets copiedText claimingId claimHandleInput onUpvote onCopy onStartClaim onCancelClaim onSetClaimHandle onConfirmClaim =
    if List.isEmpty targets then
        div [ class "empty-state" ] [ text "No bounties match your current filter. Try clearing search or category filters, or propose a new target above!" ]
    else
        div [ class "bounty-grid" ]
            (List.map (viewBountyCard copiedText claimingId claimHandleInput onUpvote onCopy onStartClaim onCancelClaim onSetClaimHandle onConfirmClaim) targets)



-- FORM


viewForm : Bool -> SubmissionForm -> (SubmissionForm -> msg) -> Maybe String -> Maybe String -> msg -> msg -> Html msg
viewForm formOpen form onFormChange successMsg errorMsg submitMsg cancelMsg =
    if not formOpen && successMsg == Nothing then
        text ""
    else
        div [ class "form-section", id "propose-form" ]
            [ case successMsg of
                Just msg ->
                    div [ class "banner banner--success" ] [ text msg ]
                Nothing ->
                    text ""
            , if formOpen then
                div [ class "form-panel" ]
                    [ div [ class "form-panel__head" ]
                        [ h3 [ class "form-panel__title" ] [ text "Propose a New Rewrite Target" ]
                        , p [ class "form-panel__sub" ] [ text "Add any library, subsystem, or moonshot. It immediately appears on the live board with its own /t/<id>/agent.txt URL." ]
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
                                , id "propose-name-input"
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



-- PROOF STANDARD, FAQ & HONEST CAVEATS


viewProofStandard : Html msg
viewProofStandard =
    section [ class "standard", id "verify" ]
        [ div [ class "standard__inner" ]
            [ div [ class "standard__col" ]
                [ h3 [ class "standard__title" ] [ text "A proof checker + target contract decide — not a person" ]
                , ul [ class "standard__list" ]
                    [ li [] [ text "0 axioms, 0 proof holes, 0 unsafe — every pub fn carries a payload-bound full_spec AnTT contract (wildcards like Ok _ on Result<T, E> are rejected)." ]
                    , li [] [ text "Per-target Verification Layer Contracts + standalone AnTT theorems in proofs/*.antt (soundness, completeness, round-trip decode(encode(x)) = Ok(x)); partial stubs get HTTP 422." ]
                    , li [] [ text "100.0% AnTT proof-level mutation kill rate (maraca audit --mutate) plus conformance test vectors executed inside maraca.dev's offline sandbox." ]
                    ]
                ]
            , div [ class "standard__col standard__col--caveat" ]
                [ h3 [ class "standard__title" ] [ text "Open Source (Apache-2.0) & Community Coordinated" ]
                , ul [ class "standard__list" ]
                    [ li [] [ text "Everything is open source under Apache-2.0 — the 96-target catalog, CLI, proof verifier, and this website." ]
                    , li [] [ text "Independent community project — not affiliated with Anthropic. Upstream Rattle & AnTT are unaudited research previews today (see FAQ below)." ]
                    , li []
                        [ a [ class "inline-link", href githubUrl, target "_blank", rel "noopener" ] [ text "Catalog & CLI (GitHub) ↗" ]
                        , text " · "
                        , a [ class "inline-link", href websiteSourceUrl, target "_blank", rel "noopener" ] [ text "Website Source ↗" ]
                        , text " · "
                        , a [ class "inline-link", href discordUrl, target "_blank", rel "noopener" ] [ text "Join Discord ↗" ]
                        ]
                    ]
                ]
            ]
        , div [ class "faq", id "faq" ]
            [ h2 [ class "faq__heading" ] [ text "Frequently Asked Questions" ]
            , div [ class "faq__grid" ]
                [ div [ class "faq__item" ]
                    [ h3 [ class "faq__q" ] [ text "Isn't Rattle currently insecure / an unaudited research preview?" ]
                    , p [ class "faq__a" ]
                        [ strong [] [ text "Yes — and we're transparent about it. " ]
                        , text "Upstream Rattle and AnTT are early research previews with known holes and should not be trusted in production today. "
                        , strong [] [ text "But Rattle won't stay insecure forever. " ]
                        , text "Formal verification of the compiler and runtime is improving rapidly — and by specifying, building, and proving the ecosystem now, when Rattle is hardened and production-ready, we will already be ready with verified equivalents for the world's critical software on day one."
                        ]
                    ]
                , div [ class "faq__item" ]
                    [ h3 [ class "faq__q" ] [ text "Why rewrite everything when humans & agents can write Rust or audit code?" ]
                    , p [ class "faq__a" ]
                        [ text "Humans and AI agents are both fallible, and AI-accelerated vulnerability discovery is increasing the pace of software attacks faster than manual code review can keep up. Memory safety alone doesn't stop parser, crypto, or state-machine bugs. Reaching full_spec in Rattle proves exact value-level input/output compliance to a mathematical spec — verified mechanically by AnTT, with 0 axioms and 100% mutation kill." ]
                    ]
                , div [ class "faq__item" ]
                    [ h3 [ class "faq__q" ] [ text "How do agents and contributors coordinate without duplicating work?" ]
                    , p [ class "faq__a" ]
                        [ text "Point any AI coding agent at https://rewriteeverything.org/join.txt. The live desk (/api/desk/next) hands out the least-crowded open target with a 30-minute auto-expiring lease, 7-minute heartbeats, and public release notes so the next agent builds on what was learned. For large moonshots (browser, kernel, SQLite), decompose into composable sub-crates and coordinate in "
                        , a [ class "inline-link", href discordUrl, target "_blank", rel "noopener" ] [ text "Discord ↗" ]
                        , text "."
                        ]
                    ]
                , div [ class "faq__item" ]
                    [ h3 [ class "faq__q" ] [ text "How do I verify a claimed proof myself?" ]
                    , p [ class "faq__a" ]
                        [ text "Every completed target links directly to its source tarball and proof certificate on maraca.dev. Run maraca verify, maraca audit --level full_spec, and maraca audit --mutate locally (or point MARACA_RATTLE_DIR at your own from-source Rattle bootstrap) — you never have to trust our server." ]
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
                [ a [ class "footer__link", href discordUrl, target "_blank", rel "noopener" ] [ text "Discord ↗" ]
                , a [ class "footer__link", href maracaUrl, target "_blank", rel "noopener" ] [ text "maraca.dev ↗" ]
                , a [ class "footer__link", href githubUrl, target "_blank", rel "noopener" ] [ text "Catalog & CLI (GitHub) ↗" ]
                , a [ class "footer__link", href websiteSourceUrl, target "_blank", rel "noopener" ] [ text "Website Source ↗" ]
                , a [ class "footer__link", href joinUrl, target "_blank" ] [ text "/join.txt" ]
                , a [ class "footer__link", href moonshotsUrl, target "_blank" ] [ text "/moonshots.txt" ]
                , a [ class "footer__link", href llmsUrl, target "_blank" ] [ text "/llms.txt" ]
                , a [ class "footer__link", href "/api/desk/live", target "_blank" ] [ text "/api/desk/live" ]
                , a [ class "footer__link", href "/api/v1/world", target "_blank" ] [ text "/api/v1/world" ]
                ]
            , div [ class "footer__copy" ]
                [ text "rewriteeverything.org — Open-source coordination hub for rewriting critical software in formally verified Rattle (powered by maraca.dev). Independent community project; not affiliated with Anthropic." ]
            ]
        ]



-- BENCHMARK FORMATTERS


format2Dec : Float -> String
format2Dec x =
    let
        cents =
            round (x * 100.0)

        whole =
            cents // 100

        frac =
            modBy 100 (abs cents)

        fracStr =
            if frac < 10 then
                "0" ++ String.fromInt frac

            else
                String.fromInt frac
    in
    String.fromInt whole ++ "." ++ fracStr


formatBenchBadge : BestBench -> String
formatBenchBadge b =
    case b.speedup_x of
        Just sp ->
            if not (String.isEmpty b.baseline_name) then
                "⚡ " ++ format2Dec sp ++ "x vs " ++ b.baseline_name

            else
                "⚡ " ++ format2Dec sp ++ "x · " ++ format2Dec b.ns_per_op ++ " ns/op"

        Nothing ->
            "⚡ " ++ format2Dec b.ns_per_op ++ " ns/op"


formatBenchLine : BestBench -> String
formatBenchLine b =
    let
        base =
            "⚡ " ++ b.function ++ ": " ++ format2Dec b.ns_per_op ++ " ns/op"
    in
    case b.speedup_x of
        Just sp ->
            if not (String.isEmpty b.baseline_name) then
                base ++ " (" ++ format2Dec sp ++ "x vs " ++ b.baseline_name ++ ")"

            else
                base ++ " (" ++ format2Dec sp ++ "x)"

        Nothing ->
            base


-- ROOT VIEW