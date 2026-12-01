
- source_spec: `_bmad-output/implementation-artifacts/spec-6-2-tokens-temas-e-tipografia.md`
  summary: Reescrever ou adaptar URLs de fontes locais (`/fonts/...`) para funcionar sob subpath versionado (`/vX.Y.Z/`) na Story 6.17.
  evidence: `app/ui/src/theme/global.css` declara `@font-face` apontando para `/fonts/...` (padrão Vite `public/`), o que exige ajuste de base/rewriting ao publicar em `/vX.Y.Z/` na Story 6.17.
