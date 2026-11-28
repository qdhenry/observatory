# Intent

An intent file is a short, version-controlled file that states what is wanted, why, and under which constraints. It is written before the spec and the plan.

This folder follows Anthropic's course "The AI-native SDLC playbook", lesson "Capture as intent.md":
https://academy.claude.com/courses/ai-native-sdlc-playbook/capture-intent

## Layout

One folder per change, named in kebab case. Each folder holds one `intent.md`.

```
intent/
  first-release/
    intent.md
```

The course shows a single `intent.md` in an `intent/` folder and gives no naming rule for several changes. The folder per change is this project's choice.

## How an intent is written

1. The originator describes the problem in their own words.
2. Claude asks what an analyst would ask: scope, users, constraints, and what success looks like.
3. Claude writes `intent.md` from the template below.
4. The originator corrects what Claude misunderstood.
5. Q, as product owner, accepts or rejects it. Accepting means setting `Status: accepted` and committing.

## Template

```markdown
# Intent: <short name>

Author: <name and role>. Status: draft.

## Problem
What people cannot do today, and what it costs them. In the originator's own terms.

## Proposed outcome
What better looks like for the user. State the result, not the design.

## Affected users and systems
Who is affected, and which systems the change touches.

## Constraints
What must hold, with the reason for each. Put what is out of scope here.

## Open questions
What is not known yet. The spec answers each one or carries it forward.
```

Status is `draft`, `accepted` or `closed`. The course shows only `draft`; the other two are this project's choice.

## Rules

- Keep it short. One screen is the aim.
- State the outcome and the constraints. Leave screens, endpoints and data models to the spec.
- State only confirmed facts. Put anything else under Open questions.
- Give the reason beside each constraint.
- A change to an accepted intent after its spec exists is a sign that the intent was wrong. Make the change in its own commit and say why.

## How the other files use it

| File | Role |
| --- | --- |
| `intent/<change>/intent.md` | What is wanted, why, and under which constraints. |
| `docs/spec/` | What was decided. The spec names the intent it comes from and shows how it meets each constraint. |
| `plans/` | How the work will be done. A plan names the intent and the spec it implements. |
| `PRODUCT.md` | Confirmed product facts that hold across every change. |
| `CLAUDE.md` | How to work in this repository. |

Claude Code does not load an intent file by itself. `CLAUDE.md` tells Claude to read the relevant one before it writes a spec or a plan.
