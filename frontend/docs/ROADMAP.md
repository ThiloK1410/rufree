# Frontend MVP roadmap

**Goal:** a group of friends finds **a day** that works for everyone. Times of day are out of scope (see FUTURE_WORK.md).

Flow: creator enters name → creates event (name, duration, timeframe) → shares link → friends enter name → mark the days they're free → everyone sees the days that fit all.

## Done
- [x] UI toolbox: tokens, neumorphic/material utilities, `switch`, showcase at `/ui`
- [x] Name screen `/` → `POST /api/user` → `/new`
- [x] New event `/new` → `POST /api/event` with `shared::event::NewEvent` (name, duration, timeframe; default: next 4 months)
- [x] Error route `/error/:code` with automatic redirect on failed requests, 404 catch-all

## Next
1. **Backend `POST /api/event`**: doesn't exist yet, so creating an event currently ends on `/error/404`. Should return `shared::event::Event` (with `id`).
2. **Session**: persist the user (id + session token from the backend) in `localStorage`; restore on load; `/` skips to `/new` when a session exists; `/new` without a session goes to `/`.
3. **Creator on events**: `NewEvent` has no creator; add the user id (or derive it from the session token on the backend).
4. **Event page `/event/:id`**: name, timeframe, duration, who has answered. Replaces the "event created" placeholder.
5. **Invite link**: copy button for `/event/:id`. Opening it without a session → name screen → back to the event.
6. **Availability onboarding**: participant taps the days they're free inside the timeframe (multi-select calendar, reusing `MonthGrid`). Consider "all free" as the default and marking busy days instead.
7. **Result**: days (or runs of consecutive days, when the duration is longer than a day) where everyone is free, best first, with who's missing on near-misses.
8. **Confirm**: creator picks the final day; everyone sees it.
9. **Small screens**: with page scroll off, the two-column form and calendar need a mobile layout or scroll boxes.

## Open questions
- JSON keys: the shared structs use `time_frame`; the original spec said `timeframe`. Duration goes over the wire as chrono's `[secs, nanos]`. Fine as long as both sides use `shared`.
- Does a multi-day duration mean the event needs consecutive free days?
