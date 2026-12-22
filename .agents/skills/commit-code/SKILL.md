---
name: commit-code
description: Regroup all unpushed work (unpushed commits, staged, unstaged and untracked files) into a few clear, tagged commits. Run only when the user types /commit-code or asks to commit or regroup the unpushed work.
---

# Commit code

**Run this only when the user types `/commit-code` or asks for it.** If you are reading it as part of the start-of-task skill check, skip it. The command itself is registered in `.claude/skills/commit-code/SKILL.md`, which points here.

Take everything that is not pushed yet and commit it again as a few commits, each with one purpose and one tag. Rough grouping is fine: the goal is a history that is easy to read, not a perfect one.

Optional argument: `fine` = one commit per task. The default is rough, usually 2 to 6 commits.

**Git rules.** Only regroup: never edit, delete or discard a file. Never rewrite a pushed commit, never push, never use `--no-verify`.

## Steps

Use Bash for these commands (PowerShell needs quotes around `@{upstream}`). Run them from the repo root.

### 1. Find the unpushed work

1. Stop and tell the user if `HEAD` is detached or a merge, rebase or cherry-pick is in progress.
2. Run `git fetch`. If it fails, continue with the remote refs you have and say so in the report.
3. Find the base, the commit where this branch leaves the remote:
   - the branch has an upstream: `git merge-base HEAD @{upstream}`
   - it has none, but `origin/<branch>` exists: `git merge-base HEAD origin/<branch>`
   - neither: `git merge-base HEAD origin/master`

   If there is no base, stop and ask.
4. Look at `git log --oneline <base>..HEAD` and `git status --short -uall`. If both are empty, say there is nothing to commit and stop.
5. Stop and ask before rewriting if the unpushed commits are not plain local work:
   - `git rev-list --count <base>..HEAD` and `git rev-list --count HEAD --not --remotes` differ: some are already pushed on another branch
   - `git log --merges --oneline <base>..HEAD` prints anything: regrouping would flatten the merge

### 2. Stage everything and check it

1. `git add -A`
2. Look through `git diff --cached --stat <base>` for files that should not be committed: keys, `.env` files, credentials, build output, large leftovers. This is a public repo.
3. List the changed files that may hold secrets, without printing the values:

   ```bash
   git diff --cached --name-only --diff-filter=d -i -G'passw(or)?d|secret|api[_-]?key|token|private key|AKIA[0-9A-Z]{16}|gh[pousr]_[0-9A-Za-z]{20}|sk-[0-9A-Za-z_-]{20}' <base> -- ':!pnpm-lock.yaml'
   ```

   Most hits are ordinary words. Look only at the ones that could be real.
4. If a file is doubtful, ask the user. Leave a file out with `git reset -q <base> -- <path>`; it stays on disk, uncommitted.

### 3. Back up

Save the old commits and all the staged work in one ref:

```bash
git update-ref refs/backup/commit-code "$(git commit-tree "$(git write-tree)" -p HEAD -m 'Backup before commit-code')"
```

This replaces the backup of the previous run. It is local and a normal push does not include it.

### 4. Plan the groups

Read the old commit messages and the text diffs (`git diff --cached <base>`), skipping `pnpm-lock.yaml` and binary files. Group by what the change is for, and give each group one tag:

| Tag | Use for | Typical paths |
|---|---|---|
| `setup` | Dependencies, build and config, `README.md` | `package.json` with `pnpm-lock.yaml`, config files, `.gitignore` |
| `agent` | Agent docs and skills | `CLAUDE.md`, `.agents/`, `.claude/` |
| `refactor` | Cleaner code with the same behaviour | `app/` except `app/content/` |
| `bug_fix` | Correcting wrong behaviour | `app/` except `app/content/` |
| `feature` | Something new or changed that visitors can see or use | `app/` except `app/content/`, general files in `public/` |
| `content` | Pages' text and images | `app/content/` with its images in `public/images/` |
| `test` | Visual and interaction tests | `visual/`, `playwright.config.ts`, `Dockerfile.visual` |

- Use only these tags. The purpose decides the tag, not the path: a new component with its test and doc update is one `feature`.
- One commit, one purpose. If a file holds changes for two purposes, split it across their commits (step 5). Don't split when the parts only work together.
- Keep together what only makes sense together, e.g. a new component and the route that uses it, or a removed page and its deleted images.
- If one tag holds clearly unrelated tasks, make a commit for each.
- Commit in the table's order, unless a commit would then need something from a later one.
- If everything is one task, make one commit. Don't split to reach a number.

Show the plan as a short list of titles and paths, marking the split files, then go on. Don't wait for approval: nothing is pushed and the backup can undo it.

### 5. Commit

1. `git reset -q <base>`. This moves the branch back and unstages everything; the files on disk don't change.
2. For each group, run `git add -A -- <paths>` (it also stages deletions), then `git commit`. Always give explicit paths, so that left-out files stay out. For a moved file, give both the old and the new path.

**Splitting a file.** Every commit but the last one that has the file gets an intermediate version of it, staged from a copy. The file on disk never changes.

1. Copy the file to a temporary folder outside the repo, and in the copy undo the changes that belong to later commits.
2. Stage the copy under the real path:

   ```bash
   mode=$(git ls-files -s -- "$file" | cut -c1-6)
   git update-index --cacheinfo "$mode,$(git hash-object -w --path="$file" "$copy"),$file"
   ```

3. Check `git diff --cached -- "$file"`: it must show only this commit's changes, and the file must make sense on its own.
4. Commit without `git add` on that file. For its last commit, `git add` the real file as usual.

Don't use `git add -p` (interactive) or hand-picked `-U0` patches (they can land on the wrong line). Split only files that exist in `<base>`.

**Message.**

```
<tag>: <Imperative title>

- <What changed, as a final result>
- <Why, when it isn't obvious>

<attribution line the session requires>
```

- Title: capital first letter, no full stop, about 60 characters with the tag and never over 72. E.g. `feature: Add project image gallery`.
- Body: 1 to 4 bullets, or none when the title says it all. Describe the final result, not the steps in the old commits.

If a commit hook fails, stop and report it.

### 6. Verify

- `git diff --stat refs/backup/commit-code HEAD` must print nothing, except files you left out in step 2 that an old commit contained. Commit anything missing in the right group.
- `git status --short` must show only the files you left out.

### 7. Report

Keep it short:

1. `git log --oneline <base>..HEAD`
2. Files left out, and why.
3. How to undo: `git reset --soft refs/backup/commit-code^` brings the old commits back, with everything else staged.
4. Only when it applies:
   - the branch is behind its remote, so it needs a rebase or merge before pushing
   - the hash in `.agents/.docs-synced` is one of the replaced commits, so the next `/sync-docs` checks everything
   - an old commit held private material: the new commits don't, but the backup still does, so don't push it

Leave the push to the user.
