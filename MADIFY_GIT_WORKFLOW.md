# Madify 11Dowski — Git Workflow Guide

This document explains how this repository is set up and how to work with it.
It is written for someone using AI-assisted development, not a professional
software engineer. Every command below is safe to copy and paste into
PowerShell.

---

## 1. The Big Picture

There are **two repositories on GitHub** involved in this project:

```text
github.com/madriztra/Madify-Source          <- the ORIGINAL developer's browser
github.com/StariX37/Madify-Source-11Dowski  <- YOUR fork (your copy on GitHub)
```

And **one copy on your computer**:

```text
G:\AI\Madify_11Dowski\                       <- your local working repository
```

Your local copy talks to GitHub through "remotes" — named shortcuts for the
repository URLs.

---

## 2. Key Terms Explained

### What is a Git remote?

A remote is simply a **named shortcut to a repository that lives somewhere
else** (usually on GitHub). Instead of typing a long URL every time, you use
a short name like `origin` or `upstream`.

### What is `origin`?

`origin` is **your personal fork**:
`https://github.com/StariX37/Madify-Source-11Dowski.git`

- This is where YOUR work is stored.
- You push your branches here.
- You are the only one who changes it.
- Backing up your project = pushing to `origin`.

### What is `upstream`?

`upstream` is the **original developer's repository**:
`https://github.com/madriztra/Madify-Source.git`

- It is a **read-only reference** for this workflow.
- You only ever *fetch* (download) from it.
- **NEVER push to upstream.** Pushing there would try to change someone
  else's project (GitHub will normally reject it anyway since you don't have
  write access).

### What is `main`?

`main` is the **default branch of your fork** — the preserved baseline of the
project as it existed when you forked it.

- It stays in sync with your fork on GitHub.
- Don't do daily work on it. It exists so you always have a clean, known
  starting point to compare against.
- Don't delete it, reset it, or force-push it.

### What is `upstream/main`?

`upstream/main` is a **remote-tracking branch**: a local snapshot of the
original developer's `main` branch.

- It is NOT a branch you work on. You cannot commit to it.
- It updates automatically every time you run `git fetch upstream`.
- It lets you see and compare what the original developer has changed,
  without touching your own code.

### What is `custom-browser`?

`custom-browser` is **your dedicated development branch**.

- **This is the branch you should always work on.**
- Every customization of the Madify browser happens here.
- It was created from `main`, so it starts with the complete project history.
- It lives on your machine and on your fork (`origin/custom-browser`).

---

## 3. Daily Development

### Start working

```powershell
cd G:\AI\Madify_11Dowski
git switch custom-browser
```

### Save your changes (locally)

```powershell
git add .
git commit -m "Describe the changes"
```

A commit is a saved checkpoint in your project's history. Write short,
honest messages, e.g. `"Add custom toolbar button"`.

### Push your changes to GitHub (back them up)

```powershell
git push
```

Because `custom-browser` already tracks `origin/custom-browser`, a plain
`git push` is enough — no extra options needed.

---

## 4. Following the Original Developer

### Download their latest changes (this changes NOTHING of your work)

```powershell
git fetch upstream
```

`fetch` only updates the `upstream/main` snapshot. Your branches, your commits,
and your files are completely untouched. It is always safe.

### See what they changed since your fork baseline

```powershell
git log --oneline main..upstream/main
```

This lists commits that exist in the original repository but not in your
`main`. Read it like a changelog.

### Compare the code side by side

```powershell
git diff main upstream/main
```

Press `Space` to page through, `q` to quit.

---

## 5. Safely Incorporating an Upstream Improvement

Do this **only when you actually want a specific improvement** — never
automatically.

1. Make sure you are on your development branch and everything is committed:

   ```powershell
   git switch custom-browser
   git status
   ```

2. Review what you are about to merge first (see step 4 above).

3. Merge upstream's changes into your branch:

   ```powershell
   git merge upstream/main
   ```

4. If Git reports **conflicts**, it means the original developer changed the
   same lines you customized. Do NOT panic and do NOT delete anything —
   ask your AI assistant to help resolve each conflict one at a time,
   keeping your customization where you want it.

5. After resolving, commit and push:

   ```powershell
   git add .
   git commit -m "Merge upstream improvements"
   git push
   ```

**Golden rule:** your `custom-browser` branch must never be overwritten by
upstream changes. Merging brings their work into yours — you stay in control
of what survives.

---

## 6. Dangerous Commands — Never Use Casually

Do not run any of these unless you fully understand the consequence and have
a specific reason:

| Command | Why it is dangerous |
|---|---|
| `git reset --hard` | **Destroys** uncommitted and committed work instantly. Never use it to "get rid of a problem". |
| `git clean -fd` | **Deletes** every file Git isn't tracking, permanently. |
| `git push --force` / `--force-with-lease` | **Overwrites history** on GitHub. Can destroy backups and other people's work. Never on `main` or `custom-browser`. |
| `git push upstream ...` | Tries to modify the **original developer's** repository. Not allowed in this workflow. |
| `git branch -D <name>` | Deletes a branch and possibly its only copy of some work. |
| `git rebase` (interactive) | **Rewrites history.** Confusing when things go wrong. |
| `git checkout -- .` / `git restore .` | Throws away all uncommitted edits. |

If a tool or tutorial suggests one of these and you are unsure — **stop and
ask before running it.**

---

## 7. Quick Reference Card

```powershell
# Where am I? What's the state?
git status
git branch -avv

# Work on my browser
git switch custom-browser
git add .
git commit -m "What I changed"
git push

# Check the original developer (safe, read-only)
git fetch upstream
git log --oneline main..upstream/main
git diff main upstream/main
```

---

## 8. Current Repository Facts (as set up)

- Local path: `G:\AI\Madify_11Dowski`
- `origin`  = `https://github.com/StariX37/Madify-Source-11Dowski.git`
- `upstream` = `https://github.com/madriztra/Madify-Source.git` (read-only)
- `main` and `upstream/main` were identical at setup time (commit `0328f01`,
  version 1.2.2) — the fork had no custom commits yet.
- `custom-browser` was created from `main` and pushed to `origin` with
  tracking enabled.
- Active branch after setup: `custom-browser`.

This file (`MADIFY_GIT_WORKFLOW.md`) is the only project file added by the
setup. No application code, documentation, or configuration was modified.
