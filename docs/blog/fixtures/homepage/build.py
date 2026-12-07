# Extracted from homepage scripts/build.py at e181075b3bc3 (I18N_PAGES only).
I18N_PAGES: set[str] = {
    "index.html", "commonpractice.html", "specra.html", "six-questions.html",
    "control-plane.html", "enterprise-mcp.html", "n8n-nodes.html",
    "portoser.html", "raisemytickets.html", "writing.html",
    "non-agentic.html", "how-it-works.html", "agent.html", "care-bus.html",
    # slice 4 — the book showcase
    # (previously EN-only oversights: no data-tr markers, absent from this set).
    "book.html",
    # slice 5 — the governed-execution use-cases landing page (re-keyed from a raw
    # EN-only rewrite into the i18n pipeline; uc.* keys + meta.use-cases.*).
    "use-cases.html",
    # Public-repo redesign — the two new top-level pages.
    "applications.html", "open-source.html",
    # slice 6 — legal & company: privacy, terms, lineage. The translated privacy /
    # terms intros carry an "English version prevails" sentence (see i18n catalogs).
    "privacy.html", "terms.html", "lineage.html",
    # Poppy engineering note. Its SVG figure labels are marked too — the diagrams are
    # read as text (they carry the protocol steps), not as decoration. poppy-slides is
    # deliberately NOT translated (George, 2026-11-19).
    "poppy.html",
    # slice 3 — the 23 specra/* service subpages (basename match; no collisions
    # with root/book pages). Shared chrome + service-directory keys are reused
    # across all of them; per-page keys are specra-<stem>.*.
    # (networking + electrical + rack folded into connectivity; auth + admin
    # folded into core — see specralabs org restructure.)
    "audio.html", "automation.html", "blueprint.html",
    "catalog.html", "commerce.html", "concierge.html", "connectivity.html",
    "core.html", "data-intelligence.html", "design.html", "export.html",
    "files.html", "geometry.html", "gitops.html", "hvac.html", "lighting.html",
    "placement.html", "port-detection.html", "portal.html",
    "security.html", "segmentation.html", "shades.html", "video.html",
}
