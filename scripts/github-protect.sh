#!/usr/bin/env bash
# Aplica no GitHub as travas do fluxo trunk + release-please (precisa de `gh`
# logado como admin do repo). Pode rodar de novo: recria os rulesets pelo nome.
#
# - ruleset "main": sem push direto, force-push ou exclusão; merge só por PR com
#   o CI verde e a aprovação do code owner (SawCunha). O admin pode mergear o
#   próprio PR sem a aprovação, mas também só por PR.
# - ruleset "tags v*": só o admin (o RELEASE_TOKEN do release-please) cria,
#   move ou apaga tags de versão.
# - environments "release" e "github-pages": publicar exige aprovação do
#   SawCunha e só sai de main.
# - Actions: GITHUB_TOKEN só leitura por padrão, sem aprovar PR; PR de fork
#   espera aprovação para rodar; só actions do GitHub e das listadas abaixo.

set -euo pipefail

REPO="${REPO:-SawCunhaOS/UaiFoot}"
OWNER_LOGIN="${OWNER_LOGIN:-SawCunha}"
OWNER_ID="$(gh api "users/${OWNER_LOGIN}" --jq .id)"
ADMIN_ROLE=5 # RepositoryRole "admin"

# Checks obrigatórios: os nomes dos jobs de ci.yml, web.yml e branch-name.yml.
CHECKS='["check (ubuntu-latest)","check (windows-latest)","determinism","calibrate","game (ubuntu-latest)","game (windows-latest)","build","branch-name"]'

ruleset() { # nome, json
  local id
  for id in $(gh api "repos/${REPO}/rulesets" --jq ".[] | select(.name == \"$1\") | .id"); do
    gh api -X DELETE "repos/${REPO}/rulesets/${id}"
  done
  gh api -X POST "repos/${REPO}/rulesets" --input - <<<"$2" --jq '"ruleset \(.name): \(.id)"'
}

ruleset main "$(jq -n --argjson checks "${CHECKS}" --argjson admin "${ADMIN_ROLE}" '{
  name: "main", target: "branch", enforcement: "active",
  conditions: { ref_name: { include: ["~DEFAULT_BRANCH"], exclude: [] } },
  bypass_actors: [ { actor_id: $admin, actor_type: "RepositoryRole", bypass_mode: "pull_request" } ],
  rules: [
    { type: "deletion" },
    { type: "non_fast_forward" },
    { type: "pull_request", parameters: {
        required_approving_review_count: 1,
        require_code_owner_review: true,
        dismiss_stale_reviews_on_push: true,
        require_last_push_approval: false,
        required_review_thread_resolution: true,
        allowed_merge_methods: ["merge", "squash"] } },
    { type: "required_status_checks", parameters: {
        strict_required_status_checks_policy: false,
        required_status_checks: ($checks | map({ context: . })) } }
  ] }')"

ruleset "tags v*" "$(jq -n --argjson admin "${ADMIN_ROLE}" '{
  name: "tags v*", target: "tag", enforcement: "active",
  conditions: { ref_name: { include: ["refs/tags/v*"], exclude: [] } },
  bypass_actors: [ { actor_id: $admin, actor_type: "RepositoryRole", bypass_mode: "always" } ],
  rules: [ { type: "creation" }, { type: "update" }, { type: "deletion" } ] }')"

for env in release github-pages; do
  jq -n --argjson id "${OWNER_ID}" '{
    reviewers: [ { type: "User", id: $id } ],
    prevent_self_review: false,
    deployment_branch_policy: { protected_branches: false, custom_branch_policies: true } }' \
    | gh api -X PUT "repos/${REPO}/environments/${env}" --input - --jq '"environment \(.name)"'
  for p in $(gh api "repos/${REPO}/environments/${env}/deployment-branch-policies" --jq '.branch_policies[].id'); do
    gh api -X DELETE "repos/${REPO}/environments/${env}/deployment-branch-policies/${p}"
  done
  gh api -X POST "repos/${REPO}/environments/${env}/deployment-branch-policies" \
    -f name=main -f type=branch --jq '"  só de \(.name)"'
done

gh api -X PUT "repos/${REPO}/actions/permissions/workflow" \
  -f default_workflow_permissions=read -F can_approve_pull_request_reviews=false
gh api -X PUT "repos/${REPO}/actions/permissions/fork-pr-contributor-approval" \
  -f approval_policy=all_external_contributors
gh api -X PUT "repos/${REPO}/actions/permissions" -F enabled=true -f allowed_actions=selected
jq -n '{ github_owned_allowed: true, verified_allowed: false, patterns_allowed: [
  "googleapis/release-please-action@*", "taiki-e/install-action@*", "pnpm/action-setup@*" ] }' \
  | gh api -X PUT "repos/${REPO}/actions/permissions/selected-actions" --input -

# Pages publicado pelo Actions (release.yml), não por branch
gh api -X POST "repos/${REPO}/pages" -f build_type=workflow 2>/dev/null \
  || gh api -X PUT "repos/${REPO}/pages" -f build_type=workflow

echo "ok. Falta o secret RELEASE_TOKEN: gh secret set RELEASE_TOKEN --repo ${REPO}"
