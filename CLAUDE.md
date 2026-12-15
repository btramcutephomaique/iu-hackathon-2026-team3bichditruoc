# Agent guide (IT Hackathon 2026 – fabric nesting)

Problem context: `CONTEXT.md` (or `README.md`). Research notes: `research/nesting_sota_2026.md`.

CONTEXT_CAP_TOKENS = 500000

(This is the context cap for THIS project; the user changes it on the line above. Do not use 300k: that is the user's default for other work.)

## Working principles

- **Measurements beat reasoning.** No change counts as an improvement until `bench.py` says so. "It looks right" is not evidence.
- **Distrust good results, including your own.** An unexpectedly large gain: first look for a bug (cheating the 1 mm gap, wrong geometry, an easy test, a measurement slip) before celebrating.
- **Separate "bad idea" from "bad implementation".** Before ruling out a direction after a failed run, work out which one failed, using numbers. If you cannot tell, write "unclear"; do not guess.
- **Criticize the previous agent's ideas.** Before choosing a candidate idea from `experiments.md`, name at least one reason it could be wrong.
- **One change per experiment.** Otherwise you cannot tell what worked.
- **Write code others can read and extend.** The final round inherits this code and the user must understand it: small functions, clear names, short comments where the geometry is hard.
- **Say what you do not know.** Keep what was measured apart from what is guessed.

## Language

This file is in English. **Write everything you put in `experiments.md` in Vietnamese** (the user reads it and must explain the decisions in Vietnamese). Keep code, identifiers, commands and the `VERDICT:` strings as they are.

## Experiment loop

Tools: `bench.py` (runs solver + checker, prints a table and a `VERDICT:` line) and `experiments.md` (the log). A solver is a CLI: `solve input.json output.json`.

For each experiment:

1. **Read the "Tóm tắt" section at the top of `experiments.md`** (best version, directions tried, "do not retry"). Read individual E entries only when needed.
2. Pick **one** untried idea. The "Ý tưởng ứng viên" left by earlier agents are reasoning, not answers or decisions (see "Avoid anchoring"): re-evaluate before choosing.
3. **Create a new E entry** (copy the E000 template): idea and hypothesis, **start time** (`date`), **tokens used so far** (if readable), status `ĐANG CHẠY`.
4. Edit the solver.
5. Run `python bench.py --solver "<solver command>"` (default `--set fast`, 33 stratified tests). Other tiers (see "Test tiers"): `std` at intermediate milestones, `stress` for the time limit, `full` / `holdout` only at big milestones; they are slow.
6. **Follow the final `VERDICT:` line exactly; do not reinterpret it.**
   - `GIỮ`: commit the code (and the `bench/best_*.json` that bench just wrote).
   - `HOÀN TÁC`: revert the solver code to the previous version (only the files you changed; no `reset --hard` or stash of the whole repo).
7. **IMMEDIATELY after `bench.py` prints the VERDICT, before starting any other experiment**, log this one:
   - the E entry: result and analysis, decision (only GIỮ/HOÀN TÁC plus the reason from the numbers), candidate ideas, **end time and duration**, **estimated tokens used by this experiment** (tokens at end − tokens at start; write "không rõ" if unreadable), status, and commit before → after in the title;
   - the "Tóm tắt" section (best version, score, table of directions tried, "do not retry").
   Never let the log pile up until the end of the session or until tokens run low. Until it is written you may not start the next experiment.

A reverted experiment is still logged: that is how later agents know what was tried.

## Test tiers (`bench/manifest_*.json`, fixed, built by `python bench.py --make-subset`)

| `--set` | Files | Use |
|---|---|---|
| `fast` (default) | 33 stratified from `official` | every experiment |
| `std` | ~98, contains `fast` | intermediate milestones |
| `stress` | 8 heaviest (many pieces × many reflex vertices) | time-limit pressure; run with the real 120 s limit |
| `holdout` | 60, disjoint from `fast`/`std` | big milestones only; **never use its results to choose ideas** (it exists to detect overfitting to `fast`) |
| `extra` | 45 self-made edge cases (circles, 256 vertices, tiny/huge pieces…) | robustness only: must stay valid; do not compare scores across ideas |
| `full` | all 1045 | final check |

The tiers match the distribution of the 1000 BTC files (`bench/manifests_report.txt`). The real judging set may differ from the training files, so do not tune to one tier's quirks. Each tier keeps its own `bench/best_<tier>.json`.

## Avoid anchoring (reading earlier agents' suggestions)

- The "Quyết định" section of an entry is **measured fact only**: GIỮ/HOÀN TÁC and the reason from `bench.py` numbers.
- "Ý tưởng ứng viên" (and the "Hướng đáng thử tiếp" table in the summary) is **that agent's reasoning in that session**: it has supporting evidence and a confidence level (thấp/vừa/cao) but is NOT a correct answer or a settled direction. **Do not follow it blindly.** Check the evidence, compare with the measurements in the summary, think of alternatives, then choose. If you do pick a candidate idea, say in the new entry why you find it sound.
- When you write candidate ideas for later agents: give the evidence (numbers, paper section, which test) and honest confidence, and keep the warning line that it is only reasoning so the reader is not anchored.

## Context budget (project cap)

The cap is `CONTEXT_CAP_TOKENS` at the top (currently 500000). Measure by **actual tokens used** in the session:

- Above **50% of the cap**: **do not start a new experiment.** Only finish the one in progress (step 7 is still mandatory).
- At **70% of the cap**: **stop and tell the user to open a new session.** The log is already complete thanks to step 7 after every experiment, so just check that the last E entry and the summary agree.
- A new session needs to read only: `CONTEXT.md`, the "Tóm tắt" section of `experiments.md`, the code of the best version, and the score summary (`bench/best_fast.json`, `summary` part only). **Do not** read the 1000 raw input/output files or the `checker/` code; you only need to know how to run `bench.py`.
- If you **cannot read** the token count, say so to the user and fall back to: **at most 5 experiments per session**.
- Record each experiment's tokens in its E title so the user can tune `CONTEXT_CAP_TOKENS` after a few sessions.

## Contest rules (from `CONTEXT.md`) and freedom within them

The only restrictions on the solver:
- Input and output are the JSON formats in `checker/README_checker.md`. Nothing else is fixed.
- **Offline at run time:** the solver must never use the network when it runs.
- **No test recognition:** never identify an instance (file name, hash, size, any fingerprint) to return a prebuilt layout. The layout must be computed from the input data. Tuned general parameters are fine; per-instance lookup tables are not. Do not overfit the 1000 training files: the judging set may use other outlines and ranges.
- **Time:** more than 2 minutes, or an invalid set, scores WA = L×W for that test (all lost). So the solver needs its own **hard internal deadline** (aim ~90–100 s wall time; the grading machine may be slower) and must always hold a valid layout to return when time runs out. `bench.py --time-limit 120` is only the outer safety net.
- **Gap risk:** one gap violation can be treated as n = 0. Aim for ≈ 1.001 mm and never trade safety for one more set.

Inside those rules you are **free and encouraged to be creative**: any language (Python, C++ with the installed g++, etc.), any representation (polygons, raster, grids, SVG, Shapely, numpy), any algorithm family. The baseline is deliberately simple and neutral; do not assume its approach is the right one.

**Tools:** if a tool would help (Python packages, a compiler, Rust, a CLI tool, Google Chrome for viewing SVG layouts or the official viewer), you may install it on the user's machine without asking, from official sources only (pip, winget, MSYS2 pacman, official installers). Constraints: never run installed code from untrusted sources; the solver must still work offline at run time; and record every installed tool or library, and any external or open-source code you adopt, in `DECLARATIONS.md` (the contest requires honest declaration of libraries and AI use; adopted pre-existing code earns no creativity/technical points, so prefer writing the core ourselves).

## Hard rules

- **Never edit `checker/`** (frozen; it is the team's shared referee). A permission rule in `.claude/settings.json` blocks Edit/Write there, but shell commands could still change it: do not.
- Keep/revert decisions follow **only** the `VERDICT:` of `bench.py`. Do not change the subset, the data source or the time limit between two comparisons (if you must, use `--reset-best` and log the reason in `experiments.md`).
- Everything in the solver must be explainable by the user (contest rule on AI-generated code: the team must understand and explain it). Prefer clear designs; explain non-obvious geometry in short comments and in the experiment log.
- When writing results: print coordinates with ≥ 9 decimals and aim for a gap ≈ 1.001 mm (see `checker/README_checker.md` §1.7).
- Contest limit: 2 minutes per test. Default `bench.py --time-limit 120`.
