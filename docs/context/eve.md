# EVE Online Domain Context

Game concepts used across the skillmon codebase. Load this before any frontend or backend context.

## Glossary

**Skill** — a trainable attribute that unlocks or improves a character's capabilities. Has a type ID, a level (0–5), and a rank (multiplier on training time).

**Skill queue** — the ordered list of skills a character is actively training or has queued. A character trains at most one skill at a time. Each entry has a start time, finish time, and target level.

**Skill point (SP)** — the unit of training progress. Accumulates based on the character's primary and secondary attributes.

**Attribute** — one of five character stats (Perception, Memory, Willpower, Intelligence, Charisma) that determine SP accrual rate for skills. Skills have a primary and secondary attribute.

**Remap** — a one-time reallocation of attribute points. Characters get one free remap per year plus bonus remaps from CCP events. Used to optimise training speed for a skill plan.

**Clone** — a backup body. Jump clones can hold implants and be jumped to; the active clone is the one currently in use.

**Implant** — a hardware inserted into a clone's brain slot. Attribute-enhancing implants (+1 to +5) increase SP accrual rate. Skill hardwirings give other bonuses.

**Character** — a player-controlled entity in EVE, authenticated via OAuth2 (ESI). Skillmon tracks one or more characters per account.

**Account** — a collection of characters belonging to one EVE Online subscription. Stored locally; linked to ESI tokens.

**ESI** — EVE Swagger Interface, the official EVE Online REST API. Provides character skills, skill queue, attributes, location, clones, and more.

**SDE** — Static Data Export. A snapshot of EVE's game data (skill types, groups, names, descriptions). Imported into the local SQLite DB at startup; not fetched from ESI at runtime.

**Type ID** — EVE's internal integer identifier for any item, including skills. The SDE maps type IDs to names and metadata.

**Skill group** — a category grouping related skills (e.g. "Spaceship Command", "Engineering"). Skills belong to exactly one group.

**Skill plan** — a user-defined ordered list of skills to train, with target levels. skillmon validates prerequisites, simulates training time, and can optimise attribute remaps.

**Plan merge** — combining the entries of several skill plans into one, in a user-chosen order, deduplicating by skill-level. Source plans' entries are appended in their stored order; a skill-level already present from an earlier source is skipped (**first occurrence wins** — its entry type and notes are kept, no later duplicate upgrades it). Source plans are never modified. Source plans' remaps are dropped. Two modes:

- **Merge to new plan (Mode 1)** — produces a brand-new plan from the union of two or more sources. No plan is the authority; merge order is just the order the user arranges the sources.
- **Merge into this plan (Mode 2)** — grows one existing **target plan** in place by appending one or more incoming plans after its current last entry. The target is always the authoritative first source, so its existing entries, their order, entry types, and its own remaps are preserved unchanged. A skill-level already in the target (or earlier in the incoming order) is skipped; if every incoming skill-level is already present the merge is a valid no-op that adds nothing.

**Skill Extractor** — an item that removes 500,000 SP from a character and produces a Skill Injector. Rules skillmon relies on:

- It can only be used while the character has at least 5,500,000 total SP, so an extraction can never take trained SP below 5,000,000.
- It takes SP only from trained skills. **Unallocated SP cannot be extracted directly**; it must first be allocated to a skill.
- A skill can't be reduced below a level that another trained skill needs as a prerequisite, so dependents must be extracted first. This affects extraction order, not the total available.

**Master Skill Plan** — a skill plan assigned to a character as the set of skills and levels to keep. Every planned level and its full prerequisite closure is **protected**, even when those prerequisites aren't listed in the plan. Plans stay global; the assignment is per character. When the plan has child plans, their skills are protected too (see **Parent plan**).

**Parent plan / child plan** — a skill plan can be assigned to one parent plan. The parent's **effective plan** is its own entries followed by each child's entries, with duplicate levels removed, and it updates live as children change. Used to build a Master Skill Plan from several smaller plans.

**Extraction Plan** — a skill plan assigned to a character listing skills trained specifically for extraction. skillmon tracks its progress and notifies when its eligible SP allows at least one Skill Extractor.

**Default Master / Extraction Plan** — app-wide plans that any character without its own Master or Extraction Plan uses. A character's own choice always wins; clearing it (or deleting its plan) falls back to the default. The Extraction page lists every character whose effective Extraction Plan is set.

**Eligible SP** — trained SP above the protected level of each skill (all of a skill's SP when the Master Skill Plan doesn't protect it). Unallocated SP is never eligible. For an Extraction Plan, each skill counts only up to the plan's target level (Science V in a plan needing Science I contributes level I's SP only). Extractions available = min(floor(eligible / 500k), floor((trained SP − 5M) / 500k)).

**Training time** — how long a skill level takes to complete. Determined by SP required, character attributes, and any implant bonuses.

**Certificate** — a CCP-defined collection of skills at specified levels representing a competency. Not directly used in skillmon yet but present in SDE.

**Alpha clone** — a character on a free (unsubscribed) EVE account. Alphas train at 50% of the Omega SP/min rate and cannot train or actively use skills above certain level caps (varies per skill; Omega-only skills drop to active level 0). ESI does not expose subscription status directly — alpha status must be inferred.

**Omega clone** — a character on an active paid subscription. Trains at full SP/min rate (primary + secondary/2) and has no skill level restrictions.

**Alpha inference** — skillmon's heuristic for determining account type since ESI has no subscription status field. Two signals are checked on every refresh:

1. **Lapsed signal** (`active_skill_level < trained_skill_level` on any skill): reliable; indicates a skill was trained above the alpha cap and is now restricted.
2. **Rate signal** (active training rate < 55% of expected Omega rate): catches accounts that have never held an Omega skill but are actively training at the reduced alpha rate. Less reliable than the lapsed signal; only fires when a skill is actively training.
   If neither signal fires, the character is treated as Omega. This means a true alpha with an empty queue and no over-cap skills will be undetectable — an acceptable gap given ESI constraints.
