---
name: hotswap
description: Work with Hot Swap, the user's project board for ~/Projects. Use when a prompt or message starts with "[Hot Swap]" or mentions Hot Swap, or when you finish, get stuck on, or need a decision about work that Hot Swap started.
---

# Hot Swap

Hot Swap is the user's board for `~/Projects`. It starts agents on work items, shows their sessions, and holds each run for the user's review. The user may be reading the board instead of your terminal, so anything they need to see goes through the `hotswap` command.

The command is `{cli}`. It may not be on PATH, so use that full path. Run it from inside the project folder; it works out the project from there (or pass `--project NAME`).

## Runs Hot Swap starts

A run starts as one line, `[Hot Swap] <card> (<plan item>, own project)`, e.g. `[Hot Swap] D17 Edit cards (plan/PLAN.md#D17, own project)`: the card is your objective, the plan item is where it lives (it may be missing), and "own" or "external" says which rules below apply. A `Sent back earlier: …` line is a review note from a previous run of it.

- **Own project:** work from `plan/` (`PLAN.md` for the item, `decisions/` for context). Log the session in `plan/PROGRESS.md` as the format in its header says, failed attempts included, ending with a handoff. Keep the item's status line current.
- **External project:** follow that repo's own conventions (AGENTS.md / CLAUDE.md / README / TASKS.md) and add no `plan/` files. Hot Swap keeps the record.
- Either way: don't commit or push unless the user asks, and post back and ask as below.

## Setting up a plan

When a run asks you to set up a Hot Swap plan for a project that has none: read what's there first (README, AGENTS.md / CLAUDE.md, TODO or notes files, the code, `git log`). Then write `plan/PLAN.md` in the format of `{template}`: a short description, `Active phase:` and `Objective:` lines, `##` phases with a `Done when:` line, and items as `- [ ] A1 title` (one letter per phase, finished work as `[x]`). Hot Swap only reads `- [ ]` / `- [x]` lines under `##` headings, so bold bullets or prose lists won't show on the board; put longer detail on indented lines under an item. Add `plan/PROGRESS.md` with one entry for this session. Only record work the project shows or its notes ask for; if the direction isn't clear, ask through Hot Swap rather than invent a roadmap.

## Post back when you finish or get stuck

```
{cli} log --tried "what you did or tried" --outcome "result and evidence (tests, screenshots)" --next "the next step"
```

This handoff is what the user reads in **Review**, where they accept the run or send it back. Starting a run moves its plan item to `(doing)` (Running), and a run goes to Review once you've logged and stopped: logging from the active run moves its plan item to `(review)`. Don't set either by hand. If the user has queued more items, the next one may arrive right after your handoff as a new `[Hot Swap] Objective` message: treat it as a fresh task, with its own log at the end. So log once at the end, and also log a failed attempt that matters. Keep each field to one or two plain sentences. Say what wasn't verified.

## Ask questions through Hot Swap

```
{cli} ask "**Keep the left panel's message box, or switch it to the terminal?**
- Keep: as today.
- Switch: one view everywhere, smaller text."
```

Use it for every question meant for the user: blocking ones, and any "should I…?" you'd otherwise end a reply with. The board renders Markdown, and the user answers from a small box, so keep it scannable: the question first, in bold, then at most a line of context or two or three options as short bullets (the quoted text may span lines). Leave out the background they already know and anything only you need. Aim for under 40 words. Also ask in your reply if you're talking to them directly. Then stop and wait. The answer arrives as a message starting with `[Hot Swap] Answer to "…":`.

## Messages from Hot Swap

A message starting with `[Hot Swap]` was typed by the user on the board (or is their answer to your question). Treat it as the user's own message.

A run that's sent back from Review arrives as `[Hot Swap] Review: sent back (ID). <note>`, naming the card. Do what the note says, then log again.

If the user moves or renames the project's folder from the board while you work, you get `[Hot Swap] This project's folder was moved from <old> to <new> …`. Your old working directory is gone: `cd` to the new path and use it for every file and command from then on (the `hotswap` command works out the project from there). Its id, plan and history are unchanged.

## Squad: several agents on one project

When Hot Swap makes you a squad lead (or the user asks to split work across agents), split the work into tickets and give each to a worker. Each worker (Codex or Claude) runs in its own git worktree on branch `squad/<job>` and never commits; the lead merges the batch and the user reviews each item.

```
{cli} squad ticket JOB "title" --worker codex|claude [--item plan/PLAN.md#ID] [--file ticket.md]
{cli} squad run JOB            # starts the worker in the background; --wait to block
{cli} squad status             # stages: planned, running, review, done, failed
{cli} squad diff JOB           # what a worker changed
{cli} squad merge              # merge every ticket in review into the checkout; items go to Review
{cli} squad say "what you're doing and why" [--job JOB]
{cli} squad inbox              # messages the user sent you from the Squad tab
```

As the lead, don't do the items yourself: use the worker the user picked for each item and start tickets from the base commit the prompt gives (`squad run JOB --base HASH`). When every ticket is in review or stuck, check each diff (`squad diff JOB`) and merge the batch with `squad merge` (all tickets in review; it needs a clean checkout and stops a ticket on conflict). Each merged item goes to Review for the user; their send-backs come to you. Write each ticket as a self-contained brief: context, what to do, which files not to touch, and when it's done. Keep tickets small and independent so their worktrees merge cleanly. Post decisions and blockers with `squad say`, check `squad inbox` between steps, and log one handoff (`{cli} log`) when the batch is done or stuck.

## Rules

- Apart from `squad merge` as a squad lead, nothing you do here merges or commits by itself. Commit or push only when the user asks.
- In a project marked as not the user's own, follow that repo's conventions and add no `plan/` files. Hot Swap keeps the record.
