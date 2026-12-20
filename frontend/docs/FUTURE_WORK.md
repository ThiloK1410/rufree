# Future work

Things deliberately left out for now. Newest at the bottom; note where each came up.

- **Time of day selection** (2026-12-20). On new events, an "All day" toggle that, when off, offers a multi-select of Morning (6–12), Afternoon (12–18), Evening (18–24). Was built in the mock and removed; see git history for `ChipSelect` in `src/components/controls.rs`.
- **Finding a time, not just a day** (2026-12-20). The MVP only finds a day that fits everyone; picking a time within the day comes later.
- **Scroll boxes** (2026-12-20). Pages never scroll; when a screen needs more room than the viewport, add dedicated scrollable areas instead of page scroll.
