# Changelog

All notable changes to this project are documented here. It is generated from
[Conventional Commits](https://www.conventionalcommits.org) by
[git-cliff](https://git-cliff.org) — do not edit it by hand.

## [0.7.4](https://github.com/sorinirimies/tui-chart/compare/v0.7.3...v0.7.4) — 2026-12-17

### ⚡ Performance

- Select nearest sites for large k-NN plots ([`e0d42c3`](https://github.com/sorinirimies/tui-chart/commit/e0d42c3cb551e28d7f3ed08458dffe7a30fa945b))

### 🧪 Tests

- **scripts:** Expect the gitea-microlab remote too ([`b8936f2`](https://github.com/sorinirimies/tui-chart/commit/b8936f282af1fa60e48e0e111cbc713072b8b8a7))

### 📦 Dependencies

- Nightly cargo update 2026-12-16 ([`ab72804`](https://github.com/sorinirimies/tui-chart/commit/ab728040d6127777889f8e1775ffe10ff093eceb))
- Nightly cargo update 2026-12-15 ([`3b354fb`](https://github.com/sorinirimies/tui-chart/commit/3b354fbf896155e7477072c5b8f221eedc7e8aad))

### 📦 Build

- Add gitea-microlab remote to justfile and remotes script ([`7fce8a9`](https://github.com/sorinirimies/tui-chart/commit/7fce8a9b34b9756e05aded7d3a4d464c2e2c76f4))

### 🔄 CI and release

- Cancel superseded runs (concurrency group) ([`726232c`](https://github.com/sorinirimies/tui-chart/commit/726232c7bdb7ec0e84c472c104418d83c1ea8fd1))

### 🔧 Chores

- **license:** Dual license under MIT OR Apache-2.0 ([`e2f1fe0`](https://github.com/sorinirimies/tui-chart/commit/e2f1fe00350e0f3e35ba9800dcdb1fba70500670))

## [0.7.3](https://github.com/sorinirimies/tui-chart/compare/v0.7.2...v0.7.3) — 2026-12-11

### 📦 Dependencies

- Upgrade dependencies 2026-12-11 ([`b950167`](https://github.com/sorinirimies/tui-chart/commit/b950167d3cd057dd79ee91463cb125c34702a16d))

## [0.7.2](https://github.com/sorinirimies/tui-chart/compare/v0.7.1...v0.7.2) — 2026-12-10

### ✨ Features

- **instruments:** ECG paper grid, calibration pulse, live SweepBuffer, R-peak/heart-rate, pleth wave, VitalsPanel with alarms; monitor demo page ([`723298f`](https://github.com/sorinirimies/tui-chart/commit/723298fd03965e8afc605c1ba019fa9b1a0b94a7))
- **instruments:** ECG monitor - bpm, rhythms (sinus/AFib/VFib/asystole), bedside sweep, noise, lead label and readout ([`7acc683`](https://github.com/sorinirimies/tui-chart/commit/7acc68339b5acd00f11aa80c0bdd9cd9faf095cf))

### 🐛 Bug fixes

- **histogram:** KDE line draws over gradient bar bodies, thicker and denser; re-record tape ([`8b66fc9`](https://github.com/sorinirimies/tui-chart/commit/8b66fc9b46974be573039d2e8b69b5396c9316d0))
- **histogram:** Draw KDE on bar bodies with the bar color as bg; keep partial tops and labels intact ([`38c206e`](https://github.com/sorinirimies/tui-chart/commit/38c206e0c225d445459c28a2d41f8a2086692499))
- **histogram:** KDE curve no longer overwrites bars and value labels; re-record tape ([`05e44f9`](https://github.com/sorinirimies/tui-chart/commit/05e44f97daa10c50e542d1880baa6b1af37221fc))
- **radial:** Crowded rings keep drawing; re-record voronoi tapes (axis tick fix) ([`32698be`](https://github.com/sorinirimies/tui-chart/commit/32698be74eabbdcb89cf3be755757048698aeea0))
- **voronoi:** Axis ticks follow the centred plot with square/bounds ([`96b468f`](https://github.com/sorinirimies/tui-chart/commit/96b468fe7e119a6af0bb5596fb46df516a09d1a0))

### 📚 Documentation

- **vhs:** Build hidden before recording so compile output never shows; re-record voronoi, scenes, treemap, histogram ([`d02a01b`](https://github.com/sorinirimies/tui-chart/commit/d02a01bcb1b3ea633bcd3e892ddcedda99b99361))
- **readme:** Histogram KDE line is opt-in ([`52cf7de`](https://github.com/sorinirimies/tui-chart/commit/52cf7de79b907d19a1442ce28474275597758fe8))
- **readme:** Move Voronoi charts down, after Treemap ([`000fd6b`](https://github.com/sorinirimies/tui-chart/commit/000fd6b63391e9db74642a09d367251c47052b41))

### 🧪 Tests

- Cover axis, gradients, sparkline, candle panes, RadialBar/RingStack in the matrix; drop dead doji branch ([`aacec6a`](https://github.com/sorinirimies/tui-chart/commit/aacec6aa5d5ccd15c818bca70e20196d0865eb66))

### 📦 Dependencies

- Upgrade dependencies 2026-12-10 ([`8603b48`](https://github.com/sorinirimies/tui-chart/commit/8603b480a0cc8479b59e065ea5251aa82d1b736a))
- Nightly cargo update 2026-12-05 ([`12678b6`](https://github.com/sorinirimies/tui-chart/commit/12678b6959bec4aa24b026662b127e0613945b7e))
- Nightly cargo update 2026-12-04 ([`f8af9d4`](https://github.com/sorinirimies/tui-chart/commit/f8af9d4a74ea5e36ff7fabea68b69640bb942404))
- Nightly cargo update 2026-12-02 ([`7f3c826`](https://github.com/sorinirimies/tui-chart/commit/7f3c8266bb4e41e41c0c325d462c2d5291e32c2b))
- Nightly cargo update 2026-12-01 ([`e0278ad`](https://github.com/sorinirimies/tui-chart/commit/e0278adc088edda3ad126952f79417039ee8b5d0))

### 🔄 CI and release

- Fix workflow parity tests for the Codeberg mirror; deps: serde_json 1.0.157 ([`dfe505c`](https://github.com/sorinirimies/tui-chart/commit/dfe505c6d01de4db44ca99c067aba633c7b8e31a))
- Skip the Git LFS pre-push check when mirroring to Codeberg ([`6b95b8b`](https://github.com/sorinirimies/tui-chart/commit/6b95b8b8eb5b270d810da9b5063b8a60d1c09e37))
- Mirror the default branch and tags to Codeberg ([`991abf6`](https://github.com/sorinirimies/tui-chart/commit/991abf679980e242d212d7e62db0dfb337bf3aca))
- Run macOS nightly in macos.yml, not on every push ([`b3938cf`](https://github.com/sorinirimies/tui-chart/commit/b3938cf029ce338d3f6052f5f9790aada9d0a2ae))

## [0.7.1](https://github.com/sorinirimies/tui-chart/compare/v0.7.0...v0.7.1) — 2026-11-27

### ✨ Features

- **voronoi-treemap:** Circle and hexagon outlines (Voronoi pie) ([`552e5d2`](https://github.com/sorinirimies/tui-chart/commit/552e5d23791ddda463406a8307d0b4c182a96428))

### 📚 Documentation

- **vhs:** Scenes tape cycles the 5 scenes once, then delaunay and select ([`d30272a`](https://github.com/sorinirimies/tui-chart/commit/d30272a9cb35577a9e0c691c79dfa55309f78b65))

## [0.7.0](https://github.com/sorinirimies/tui-chart/compare/v0.6.12...v0.7.0) — 2026-11-27

### ✨ Features

- Optional tachyonfx feature with animated chart Transitions ([`6311818`](https://github.com/sorinirimies/tui-chart/commit/63118186b5877713bbf9ed012a8de5b19fdb607b))
- Add VoronoiChart and VoronoiTreemap ([`a30dabb`](https://github.com/sorinirimies/tui-chart/commit/a30dabb79365695a42e256d06c5ae8ab2967ca6f))

### ♻️ Refactor

- Remove TachyonFX feature, cyberpunk effects and the Voronoi pie ([`3779ff2`](https://github.com/sorinirimies/tui-chart/commit/3779ff2982713b9d8aa83ae2df743831a4c2ce64))

### 📚 Documentation

- **readme:** List LineChart then Voronoi charts first ([`5178a62`](https://github.com/sorinirimies/tui-chart/commit/5178a62126bc5838ad7462e8cef44737f3dbc0f9))
- **readme:** Feature Voronoi charts at the top of the table and gallery ([`aca3d81`](https://github.com/sorinirimies/tui-chart/commit/aca3d81e09210370766fdf8ffb6cc16ae329f45a))

## [0.6.12](https://github.com/sorinirimies/tui-chart/compare/v0.6.11...v0.6.12) — 2026-11-27

### 📦 Dependencies

- Upgrade dependencies 2026-11-27 ([`7eb0505`](https://github.com/sorinirimies/tui-chart/commit/7eb05051fdc3ba10cdb19bdfa57f487ffa84a51b))

## [0.6.11](https://github.com/sorinirimies/tui-chart/compare/v0.6.10...v0.6.11) — 2026-11-26

### 📦 Dependencies

- Upgrade dependencies 2026-11-26 ([`fa3caa5`](https://github.com/sorinirimies/tui-chart/commit/fa3caa5db68c170230ece4adb0449c685bac5bdf))

### 🔄 CI and release

- Move the nightly failure notice into scripts/ci/notify_failure.nu ([`03bc149`](https://github.com/sorinirimies/tui-chart/commit/03bc1493937e71e6a71e60f023c30c48469d8195))
- Open an issue when the nightly fails; fix header comment ([`df109b1`](https://github.com/sorinirimies/tui-chart/commit/df109b16708d4e7d8a343c5b72d1f83d03446a8f))

## [0.6.9](https://github.com/sorinirimies/tui-chart/compare/v0.6.8...v0.6.9) — 2026-11-24

### 🐛 Bug fixes

- **vhs:** Prebuild gauge example so gif doesn't show compile output ([`d7cba7d`](https://github.com/sorinirimies/tui-chart/commit/d7cba7d4f55ea911cb4668cc02af58632ef0f64e))

### 📦 Dependencies

- Cargo update ([`fe540a3`](https://github.com/sorinirimies/tui-chart/commit/fe540a3461d68b54a39e3375f0b63daa49407db9))
- Nightly cargo update 2026-11-23 ([`b74e974`](https://github.com/sorinirimies/tui-chart/commit/b74e9740b585c237ed14abe8d841101d9f5d41c0))

## [0.6.8](https://github.com/sorinirimies/tui-chart/compare/v0.6.7...v0.6.8) — 2026-11-23

### 🐛 Bug fixes

- **treemap:** Hide labels on tiles too narrow to show them ([`792f006`](https://github.com/sorinirimies/tui-chart/commit/792f0063db88bdf162cc2d6dd87bd79765fbcf53))

## [0.6.7](https://github.com/sorinirimies/tui-chart/compare/v0.6.6...v0.6.7) — 2026-11-23

### 🐛 Bug fixes

- **treemap:** Clip tile labels by display width and ellipsize ([`d00911d`](https://github.com/sorinirimies/tui-chart/commit/d00911d416fe7f1bb9b7c1d6ffed7ee780141abf))

### 🧪 Tests

- **treemap:** Re-bless golden output for ellipsized labels ([`fe12722`](https://github.com/sorinirimies/tui-chart/commit/fe127221ec183fc967c9e8554156d2a00bddd1b4))

### 📦 Dependencies

- Nightly cargo update 2026-11-22 ([`9fb4fa5`](https://github.com/sorinirimies/tui-chart/commit/9fb4fa5016f42a440cdc9dd3c25820c1b6e6aaa7))
- Nightly cargo update 2026-11-21 ([`2b9646f`](https://github.com/sorinirimies/tui-chart/commit/2b9646f47c6bd63ca7278caf96f77b6d20fd9b87))
- Nightly cargo update 2026-11-20 ([`e161deb`](https://github.com/sorinirimies/tui-chart/commit/e161debbecf1f409c202d701f95a20139a30e209))
- Nightly cargo update 2026-11-19 ([`24add0c`](https://github.com/sorinirimies/tui-chart/commit/24add0c05f7fb6ab82f292615b7762cc0e5cee4c))
- Nightly cargo update 2026-11-18 ([`074e5d7`](https://github.com/sorinirimies/tui-chart/commit/074e5d7cb318f2b1845858082cef2080d4613a42))
- Nightly cargo update 2026-11-17 ([`195eca8`](https://github.com/sorinirimies/tui-chart/commit/195eca8539bd91b0c1f8f0964c11f4a6c07255dc))
- Nightly cargo update 2026-11-14 ([`1471cbf`](https://github.com/sorinirimies/tui-chart/commit/1471cbf0e945cb451c80709df5232c5df6387762))

## [0.6.6](https://github.com/sorinirimies/tui-chart/compare/v0.6.5...v0.6.6) — 2026-11-13

### 📦 Dependencies

- Upgrade dependencies 2026-11-13 ([`03774f8`](https://github.com/sorinirimies/tui-chart/commit/03774f8e7034276e0095fa245f5c4841821d4000))
- Nightly cargo update 2026-11-12 ([`df79ae0`](https://github.com/sorinirimies/tui-chart/commit/df79ae0b4a474c6fb20455a3b89f1f22bff2a7bc))

## [0.6.5](https://github.com/sorinirimies/tui-chart/compare/v0.6.4...v0.6.5) — 2026-11-10

### 📦 Dependencies

- Bump tui-nuances to 0.1.11 ([`12087b9`](https://github.com/sorinirimies/tui-chart/commit/12087b97053879e3e0d2439dae2f4567ac0b47d4))
- Nightly cargo update 2026-11-10 ([`fe95720`](https://github.com/sorinirimies/tui-chart/commit/fe9572002fdb849036b9c6dc43f2319766d7637b))
- Nightly cargo update 2026-11-09 ([`46abb6a`](https://github.com/sorinirimies/tui-chart/commit/46abb6ae8da5d843cf033fa3307c3a9a230c3588))
- Nightly cargo update 2026-11-07 ([`d48280d`](https://github.com/sorinirimies/tui-chart/commit/d48280d39753c064b14e8588ed38c1e7ab641829))
- Nightly cargo update 2026-11-06 ([`588df1d`](https://github.com/sorinirimies/tui-chart/commit/588df1df5d4a8517b9084042748dbeddf8c2f671))

### 🔄 CI and release

- **gitea:** Check the MSRV on Gitea too, with the same command as GitHub ([`eaf95dd`](https://github.com/sorinirimies/tui-chart/commit/eaf95dd775b8ebd45799799394cd5af4a565de75))
- Download archives to a file so curl retries a dropped transfer, instead of piping into tar ([`c4dab61`](https://github.com/sorinirimies/tui-chart/commit/c4dab61b2cef5554ef35cbb003f78eab9fc1c939))
- The Dependabot sweep asks for a rebase on conflicts and keeps going after a failed merge ([`824016c`](https://github.com/sorinirimies/tui-chart/commit/824016c7b3490330aab6cb6beba901681e1bf3f9))

## [0.6.4](https://github.com/sorinirimies/tui-chart/compare/v0.6.3...v0.6.4) — 2026-11-05

### 🐛 Bug fixes

- **ci:** The version bump does not stage the ignored fuzz/Cargo.lock ([`5b5a672`](https://github.com/sorinirimies/tui-chart/commit/5b5a67206075abf0697030576bbc556951a484cf))

### ♻️ Refactor

- Remove dead_code allows the build doesn't need; gate on unused dependencies ([`1332be7`](https://github.com/sorinirimies/tui-chart/commit/1332be70fed8419cfff002d3e368b604cae79db6))

### 📦 Dependencies

- Upgrade dependencies 2026-11-05 ([`fe50f96`](https://github.com/sorinirimies/tui-chart/commit/fe50f968beecb0919b758e19fd23f08292e583d1))

### 📦 Build

- Align tooling with the library template ([`3677fa1`](https://github.com/sorinirimies/tui-chart/commit/3677fa14def4b19f8e91c240715ab6c8a48914bf))

### 🔄 CI and release

- Bump softprops/action-gh-release from 2 to 3 (#7) ([`25857c0`](https://github.com/sorinirimies/tui-chart/commit/25857c018e25960c80ba59da4d4b0af535e4f7b5))
- Merge green Dependabot PRs, majors included, with a nightly sweep; nightly commits skip ignored lockfiles ([`3ab82dc`](https://github.com/sorinirimies/tui-chart/commit/3ab82dc324d7c9933da70b0a5cd30be89adf98e8))
- Bump dependabot/fetch-metadata from 2 to 3 (#8) ([`4202c33`](https://github.com/sorinirimies/tui-chart/commit/4202c339de3ac612564ef07cb417ce154b9596eb))
- Scan the git history for secrets with gitleaks ([`c640c78`](https://github.com/sorinirimies/tui-chart/commit/c640c78470eea6439434b830805f884eb41ab75d))

## [0.6.3](https://github.com/sorinirimies/tui-chart/compare/v0.6.1...v0.6.3) — 2026-11-02

### 🐛 Bug fixes

- **ci:** Pin rs-clippy-check to v6.1.1 (no floating v6 tag) ([`900e94e`](https://github.com/sorinirimies/tui-chart/commit/900e94e97eac3e023ebce10ec0e4cb26dc3eb0af))
- **ci:** Drop git-cliff remote lookup that 404s on Gitea ([`b3dacab`](https://github.com/sorinirimies/tui-chart/commit/b3dacab00afcf31148ef52bf0b78a352e3f573ee))

### 📚 Documentation

- Drop the per-repo agent rules skill; the shared skills cover it ([`5de9440`](https://github.com/sorinirimies/tui-chart/commit/5de944031267fd3927d37dc20d6398c891fc1925))
- This repo's agent rules as a project skill in .agents/skills ([`c05faf8`](https://github.com/sorinirimies/tui-chart/commit/c05faf84f9d1074e342a1f304525dec860e047b1))
- Move agent rules from .zed/rules.md to AGENTS.md ([`1115e96`](https://github.com/sorinirimies/tui-chart/commit/1115e963914c2edbd4864e2221f19c51d7653577))

### 🔄 CI and release

- Bump workflow actions ([`729fa76`](https://github.com/sorinirimies/tui-chart/commit/729fa76a30b2b16de084f2f07240dcfdf20128a9))

### 🔧 Chores

- Remove AGENTS.md ([`6accf71`](https://github.com/sorinirimies/tui-chart/commit/6accf71591667628e811a66930bdd97de1b8ecf3))

## [0.6.1](https://github.com/sorinirimies/tui-chart/compare/v0.6.0...v0.6.1) — 2026-10-28

### ✨ Features

- Enable the tui-nuances theme feature by default ([`19a16fe`](https://github.com/sorinirimies/tui-chart/commit/19a16fed02279629ae4cd9a7a0e10a3fc3ba5e02))

### 📦 Dependencies

- Bump tui-nuances to 0.1.10 ([`671d55b`](https://github.com/sorinirimies/tui-chart/commit/671d55bc4d90c464481752e10ed6f9ab0ee703c3))
- Update Cargo.lock ([`d2eee1c`](https://github.com/sorinirimies/tui-chart/commit/d2eee1cd61399b65fcb429c6a9b77eb361d3b2c8))

### 🔄 CI and release

- Stop dependabot bumping the MSRV toolchain pin ([`98c5919`](https://github.com/sorinirimies/tui-chart/commit/98c5919019e755c3708b15f8f89e3e3cce85af53))
- Automerge uses GH_PAT so workflow-file PRs can merge ([`0f4003d`](https://github.com/sorinirimies/tui-chart/commit/0f4003d6b1c05c99bcafc46be443118e50d3664c))
- Bump actions/upload-artifact from 4 to 7 (#2) ([`53c0077`](https://github.com/sorinirimies/tui-chart/commit/53c0077fefed04ff0c60f0f87fd6f31d16f413d3))
- Bump softprops/action-gh-release from 2 to 3 (#6) ([`d1d01a0`](https://github.com/sorinirimies/tui-chart/commit/d1d01a0fab60a9666c3aff6a001750824d297f21))
- Bump actions/checkout from 4 to 7 (#5) ([`3f3a9ff`](https://github.com/sorinirimies/tui-chart/commit/3f3a9ffe6b8fa342dc12c105842f7e099816614a))
- Bump clechasseur/rs-clippy-check from 4 to 5 (#3) ([`9047323`](https://github.com/sorinirimies/tui-chart/commit/9047323e869e134af3d1920429b10c469ef8371c))
- **gitea:** Nightly workflow-action bumps ([`e02a030`](https://github.com/sorinirimies/tui-chart/commit/e02a0306bebf948501db48333f08781a4d2243d2))
- Automerge major dependabot bumps too ([`97461e2`](https://github.com/sorinirimies/tui-chart/commit/97461e200284a0d50ed9616de0f8e6ea960881b5))
- Automerge green PRs (workflow_run) + dependabot for actions ([`fffaae7`](https://github.com/sorinirimies/tui-chart/commit/fffaae7ecc9aac78ef8952e1f8d8f521291c075b))

### 🔧 Chores

- Bump tui-nuances to 0.1.7 ([`0a169a1`](https://github.com/sorinirimies/tui-chart/commit/0a169a172ceb510df78c09a3f6ef4e18056fb3d0))

## [0.6.0](https://github.com/sorinirimies/tui-chart/compare/v0.5.1...v0.6.0) — 2026-10-25

### ✨ Features

- Pie hits, instrument hits, hidden funnel/radial, View zoom/pan, FxExt, Gauge::zones, chamfered treemap; coverage CI; interactivity guide ([`f06e461`](https://github.com/sorinirimies/tui-chart/commit/f06e4612932e8e6fa6f22c47bfb4bd5e953ce514))

## [0.5.1](https://github.com/sorinirimies/tui-chart/compare/v0.5.0...v0.5.1) — 2026-10-25

### 🐛 Bug fixes

- **effects:** Glow skips cells without a background; re-record cyber demo ([`63995af`](https://github.com/sorinirimies/tui-chart/commit/63995afe281d71b5a7b3e65932ab2fad311f1ef4))

### 🧪 Tests

- **effects:** Glow needs an explicit background ([`bbdc2e0`](https://github.com/sorinirimies/tui-chart/commit/bbdc2e0d8ccd883a9b7fa482baffda6c0fd2a5de))

### 🔧 Chores

- Reset version before bump ([`d7f8900`](https://github.com/sorinirimies/tui-chart/commit/d7f8900d0e4db52a9e214ca422c49010088409c7))

## [0.5.0](https://github.com/sorinirimies/tui-chart/compare/v0.4.0...v0.5.0) — 2026-10-24

### ✨ Features

- Mouse interactivity for every chart (HitMap, Interaction, tooltips, legend toggling) (#1) ([`7521260`](https://github.com/sorinirimies/tui-chart/commit/7521260cbfae62e758b226753d76d7d0c3e97e14))

## [0.4.0](https://github.com/sorinirimies/tui-chart/compare/v0.3.0...v0.4.0) — 2026-10-24

### ⚠️ Breaking changes

- Remove shader backdrop; calmer cyber demo and sparser oscilloscope graticule ([`38e4d1b`](https://github.com/sorinirimies/tui-chart/commit/38e4d1ba4117584f7801bd789462a2960c469434))

### ✨ Features

- Remove shader backdrop; calmer cyber demo and sparser oscilloscope graticule ([`38e4d1b`](https://github.com/sorinirimies/tui-chart/commit/38e4d1ba4117584f7801bd789462a2960c469434))

### 📚 Documentation

- Document shader feature ([`5cd5e9f`](https://github.com/sorinirimies/tui-chart/commit/5cd5e9f4ed57337ef3a26d9baf81b1daf6228e1f))
- Move effects section above License ([`b927d24`](https://github.com/sorinirimies/tui-chart/commit/b927d24463c798a3f904dfe974597d9ecf2cb69f))
- Drop duplicate cyber gif ([`490e2f3`](https://github.com/sorinirimies/tui-chart/commit/490e2f3ad884def671721cf161b5e85b9415b8cd))

## [0.3.0](https://github.com/sorinirimies/tui-chart/compare/v0.2.0...v0.3.0) — 2026-10-24

### ✨ Features

- Fx glow/scanlines/chamfer frames and optional GPU ShaderBackdrop (tui-shader) ([`649fe0e`](https://github.com/sorinirimies/tui-chart/commit/649fe0eccc343ad8181295d6e5185023b21f8f61))

## [0.2.0](https://github.com/sorinirimies/tui-chart/compare/v0.1.5...v0.2.0) — 2026-10-24

### ✨ Features

- Oscilloscope, Spectrum, DotMatrix, RadarScope and HexMap instrument widgets ([`3d674a9`](https://github.com/sorinirimies/tui-chart/commit/3d674a9f2bc997db8dd14c46d4bbbb6d5b3565b5))
- **gauge:** 12 new styles (dial, meter, reticle, ring, chevron, smooth, dots, led, battery, level, thermometer, signal); add RadialBar and RingStack ([`38e5cba`](https://github.com/sorinirimies/tui-chart/commit/38e5cba46380523b25e17d2c109a4bfb9a7acc73))
- **examples:** Pie chart demo, tape and gif; embed in README ([`d2dbd7e`](https://github.com/sorinirimies/tui-chart/commit/d2dbd7e8ed646a9927550547f426da9e7f42b557))
- Re-export tui-piechart (default 'piechart' feature) so one dependency covers charts and pies ([`0dfc667`](https://github.com/sorinirimies/tui-chart/commit/0dfc66755eb9b5e35f68a535ff98e8a3f04f2f64))

### 🔧 Chores

- **just:** Release recipes skip the bump confirmation prompt ([`26846b5`](https://github.com/sorinirimies/tui-chart/commit/26846b5a750b56542605953d15e2619e0082fabf))

## [0.1.5](https://github.com/sorinirimies/tui-chart/compare/v0.1.4...v0.1.5) — 2026-10-22

### 🐛 Bug fixes

- **calendar:** Robust labels, flat/NaN/inf handling, zero_empty, wider cells, legend sizing ([`85eef5c`](https://github.com/sorinirimies/tui-chart/commit/85eef5c14113489256456aeb42e2c3808f0ff700))

## [0.1.4](https://github.com/sorinirimies/tui-chart/compare/v0.1.3...v0.1.4) — 2026-10-22

### ⚠️ Breaking changes

- **paired_bars:** Rename Comparison to PairedBars; feat: label_color ([`8ab9e58`](https://github.com/sorinirimies/tui-chart/commit/8ab9e58b97d2b99a301c2ffc343f71a6547279ec))

### ♻️ Refactor

- **paired_bars:** Rename Comparison to PairedBars; feat: label_color ([`8ab9e58`](https://github.com/sorinirimies/tui-chart/commit/8ab9e58b97d2b99a301c2ffc343f71a6547279ec))

## [0.1.3](https://github.com/sorinirimies/tui-chart/compare/v0.1.2...v0.1.3) — 2026-10-22

### ✨ Features

- **comparison:** Comparison, before/after bar pairs per measure, inline or stacked, with a legend ([`186be45`](https://github.com/sorinirimies/tui-chart/commit/186be452b778a8c4ceeb45be1599eb4417f77dac))
- Lollipop, slope, calendar, violin, rose, stacked-area and sankey charts; boxplot mean/notches/jitter; Monochrome accessibility wrapper; golden tests, docs examples ([`3fd18e1`](https://github.com/sorinirimies/tui-chart/commit/3fd18e162aa5ad57e6d10240edae0f1c351f5003))

### 🐛 Bug fixes

- **annotation:** Labels of close vertical lines go on separate rows instead of printing over each other, and over the lines ([`7f87d1f`](https://github.com/sorinirimies/tui-chart/commit/7f87d1f3d561c44d10e03c471f750a3e3bd9a5c0))

### 📚 Documentation

- **comparison:** Demo gif ([`4800427`](https://github.com/sorinirimies/tui-chart/commit/4800427c390321eadc007175b78c0f68c6ca58b5))

### 📦 Dependencies

- Nightly library update (#1) ([`f5efe6f`](https://github.com/sorinirimies/tui-chart/commit/f5efe6f5aa25adb14dd3a59f4996fbb3d516d942))
- Nightly library update (#1) ([`18937b9`](https://github.com/sorinirimies/tui-chart/commit/18937b94aff9135355916caec3deff6eee3bdb3e))

### 🔄 CI and release

- Nightly update pushes to main directly like tui-spinner (no manual-merge PR) ([`1bd98a5`](https://github.com/sorinirimies/tui-chart/commit/1bd98a53208ae5082ec381969b595e0520eab362))

## [0.1.2](https://github.com/sorinirimies/tui-chart/compare/v0.1.1...v0.1.2) — 2026-10-18

### ✨ Features

- **heatmap,radar,treemap,waterfall:** Stretch-to-fit heatmap, filled radar with ring values and legend, treemap gutters and group headers, waterfall grid ([`7dd66b3`](https://github.com/sorinirimies/tui-chart/commit/7dd66b3b02430f0b2f29d33c6858bebdafe06fc3))
- **sparkline,bullet,histogram,depth:** Area/win-loss sparklines with smoothing, 3-row bullets with eighth precision, histogram mean/median markers, gradient depth fills ([`a2e28b2`](https://github.com/sorinirimies/tui-chart/commit/a2e28b2592effe72be99defc1113cfd6d3250a6c))
- **gauge,funnel:** Redesign gauge (solid tracks, rich arc, segmented style) and tapering funnel with drop-off ([`cb3bf03`](https://github.com/sorinirimies/tui-chart/commit/cb3bf03db3cb2eae83d06071f4eb71b9fa7f8db4))
- Funnel, Bullet, BubbleChart; faster line/area rendering; force-push just recipes ([`4d613a6`](https://github.com/sorinirimies/tui-chart/commit/4d613a6e75e6425f7a68308699b19826fa99e2ba))
- Add ChartStack example, tape and gallery entry ([`92c42dc`](https://github.com/sorinirimies/tui-chart/commit/92c42dc1f6e964cdc107e41583d5edb0de76b716))

### 🐛 Bug fixes

- **scripts:** Ask() reads piped stdin instead of blocking on the tty; tests run with empty stdin ([`e9c6841`](https://github.com/sorinirimies/tui-chart/commit/e9c6841f7c73ae749429c60c067d96b00b2e0551))
- **scripts:** Bump skips duplicate clippy/test (--skip-checks), quiet nu test runner ([`718f1ba`](https://github.com/sorinirimies/tui-chart/commit/718f1ba95e94c19872c1e8d4000b79a54a1de752))

### 📚 Documentation

- Drop duplicate showcase GIF from README ([`4125b98`](https://github.com/sorinirimies/tui-chart/commit/4125b9845593e555ead6538a018939b597626137))
- Add chart gallery to README and regenerate demo GIFs ([`c4c886e`](https://github.com/sorinirimies/tui-chart/commit/c4c886e70a1f2d0421761924092e90b12b1d952f))

### 🧪 Tests

- Cover funnel, bullet, bubble options; docs: README feature table; regenerate GIFs ([`8895c75`](https://github.com/sorinirimies/tui-chart/commit/8895c75e1c7ac7297216ec7842641b0f82984c73))

### 📦 Dependencies

- Nightly library update (#1) ([`33feed8`](https://github.com/sorinirimies/tui-chart/commit/33feed82f412d76cf1da531f19bb9eb86a41af27))
- Nightly library update (#1) ([`5ae36e7`](https://github.com/sorinirimies/tui-chart/commit/5ae36e78d42785828d2d7f81d6ece1f0762215b0))

### 🔧 Chores

- **vhs:** Remove themes tape and gif ([`9b74857`](https://github.com/sorinirimies/tui-chart/commit/9b748575dba7ea048a6bd4a1784f9650aee694e6))
- Improve git-cliff config; regenerate changelog; remote-safe push recipes ([`4f2f30e`](https://github.com/sorinirimies/tui-chart/commit/4f2f30e25efb176f314988a68015e7e7690d3bff))
- **just:** Align push/force/sync/release recipes with sibling repos ([`7cc8d31`](https://github.com/sorinirimies/tui-chart/commit/7cc8d31802b220351388b8192c13aaa7e59792be))
- Alias push-all-force ([`0886ec2`](https://github.com/sorinirimies/tui-chart/commit/0886ec2ab53bdb9c3d59b8a715dec3a88baf2e82))
- Remove duplicate showcase tape/gif; vhs-showcase builds tui_chart.gif ([`b69dc71`](https://github.com/sorinirimies/tui-chart/commit/b69dc710c093c94d4ede5fbcfbd45bd44ad12565))
- **justfile:** Push/pull current branch instead of hardcoded main ([`000270e`](https://github.com/sorinirimies/tui-chart/commit/000270e47b453fa03b1fe06118827c2fd820da16))
- **justfile:** Skip unconfigured remotes in *-all recipes ([`e5cd0fa`](https://github.com/sorinirimies/tui-chart/commit/e5cd0fa5f448e286ebcf40f1cf1949d1a10fb4f7))

## [0.1.1](https://github.com/sorinirimies/tui-chart/releases/tag/v0.1.1) — 2026-10-14

### ✨ Features

- Make theming an optional "theme" feature ([`c8e32f9`](https://github.com/sorinirimies/tui-chart/commit/c8e32f9f483d5c296fe49e3f5af4a12a1878e761))
- Shared theming via tui-nuances ([`0bb5253`](https://github.com/sorinirimies/tui-chart/commit/0bb5253ee0308b42399a5d43cd9f83d503cd3b1d))
- Theme::from_base for app-provided themes ([`eb97986`](https://github.com/sorinirimies/tui-chart/commit/eb979869b49ddaa6fb70b6c478c7c8a278370563))
- Macros/architecture, robustness tests, fuzz, audit+deny workflows, nushell tests ([`cc90e1f`](https://github.com/sorinirimies/tui-chart/commit/cc90e1ff1c4c57e018f98d11b05df904ace8ee27))
- Braille candles/bars, Marker everywhere, sextant, overlap policy; restyle tapes like tui-rating ([`fc55baf`](https://github.com/sorinirimies/tui-chart/commit/fc55baf6a821e346f619b54c7d9cfd71c9e43d85))
- Themes, styling, serde feature, theme-switching examples, docs, negative bars, KDE ([`8ea79b9`](https://github.com/sorinirimies/tui-chart/commit/8ea79b969e7b97675177beb0e156ab8108a627cd))
- Annotations, crosshair, log/spline/error bars, indicators, stream, time axis, stack ([`7f0ca48`](https://github.com/sorinirimies/tui-chart/commit/7f0ca483568cb67b21791fd542e70b57b8e41f60))
- Sparkline, gauge, radar, boxplot, waterfall, gantt, depth, renko, treemap ([`c4b7658`](https://github.com/sorinirimies/tui-chart/commit/c4b7658c131f7a68d9acd20f3878fce7b8e7f7af))
- Tui-chart widgets, examples, tapes, docs ([`90fa8cd`](https://github.com/sorinirimies/tui-chart/commit/90fa8cdf17fd16b03ce251fcf53706fba919f06e))

### 🐛 Bug fixes

- Doc code blocks in lib.rs ([`b808a60`](https://github.com/sorinirimies/tui-chart/commit/b808a6077df7964d9054378bb51e4c176484ad30))

### 📚 Documentation

- Re-record demos showing results only; reference tui-nuances version ([`8d1e90b`](https://github.com/sorinirimies/tui-chart/commit/8d1e90b7adf12e5fb62bdda16f0e820fbeef77da))
- Generated demo GIFs, 2-row help footer ([`5ecc16e`](https://github.com/sorinirimies/tui-chart/commit/5ecc16e9c3499a807d9581e93d8bb39baf9914c5))

### 🔄 CI and release

- Prebuilt Nushell, cargo-deny + cargo-audit security workflow ([`4893c9a`](https://github.com/sorinirimies/tui-chart/commit/4893c9ade7614534f97a00a3a237602b5fc3b702))

### 🔧 Chores

- Depend on tui-nuances 0.1.6 from crates.io ([`4069a83`](https://github.com/sorinirimies/tui-chart/commit/4069a8395f6b99831381fe6b0fc9110255a67494))
- Depend on tui-nuances 0.1.6 ([`8927821`](https://github.com/sorinirimies/tui-chart/commit/89278213e38ec0b99efab66b73724508f10e610b))
- Depend on tui-nuances 0.1.5 ([`67ab26a`](https://github.com/sorinirimies/tui-chart/commit/67ab26acbc1368065511d327f82bcf133cba853a))
- Remove gitea migration script ([`606acdf`](https://github.com/sorinirimies/tui-chart/commit/606acdf790bb36d6e9035074a87105f28a02b364))
- Remove gitea migration script ([`25f9954`](https://github.com/sorinirimies/tui-chart/commit/25f995436a1d40800c90b01137ad619e6f8918ae))
- Stub new chart modules ([`322f1ff`](https://github.com/sorinirimies/tui-chart/commit/322f1ff34252181d28130789a9fe21cddd873ab8))


