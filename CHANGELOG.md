# Changelog

## [0.64.0](https://github.com/alkanna/quarry/compare/v0.63.0...v0.64.0) (2026-12-17)


### Features

* system notification and dock bounce for agent approvals waiting in the background ([#330](https://github.com/alkanna/quarry/issues/330)) ([5707fb7](https://github.com/alkanna/quarry/commit/5707fb795418d89d5d0add7181e36eaeb71c328f))

## [0.63.0](https://github.com/alkanna/quarry/compare/v0.62.1...v0.63.0) (2026-12-10)


### Features

* PostgreSQL custom session variables, with agents kept off pinned settings ([#328](https://github.com/alkanna/quarry/issues/328)) ([7531151](https://github.com/alkanna/quarry/commit/75311517b105319cc4aa3dff79c40856816c9b16))

## [0.62.1](https://github.com/alkanna/quarry/compare/v0.62.0...v0.62.1) (2026-12-09)


### Bug Fixes

* a document opened under its row in the Shell results gets the full height, not the space of its row count ([#325](https://github.com/alkanna/quarry/issues/325)) ([7ebbed3](https://github.com/alkanna/quarry/commit/7ebbed39a298d0337c821a10f0f55d6aef21d366))

## [0.62.0](https://github.com/alkanna/quarry/compare/v0.61.0...v0.62.0) (2026-12-05)


### Features

* Aggregate results can be copied and exported, from the result bar or a row menu ([#321](https://github.com/alkanna/quarry/issues/321)) ([6017819](https://github.com/alkanna/quarry/commit/6017819d1e67b843cad86513e62b453bc1ff7e43))
* hovering an ObjectId shows when it was created, in the grid and the document tree ([#323](https://github.com/alkanna/quarry/issues/323)) ([ac68219](https://github.com/alkanna/quarry/commit/ac682190fcb607c0906eead379d9202bd81c092a))


### Bug Fixes

* a long string no longer widens the document side panel and cuts off the start of its field names ([#322](https://github.com/alkanna/quarry/issues/322)) ([1c96542](https://github.com/alkanna/quarry/commit/1c96542fa76ea5829f716cf1ea45ed6e53b447c2))

## [0.61.0](https://github.com/alkanna/quarry/compare/v0.60.1...v0.61.0) (2026-11-28)


### Features

* a funnel on SQL column headers filters on that column from a quick menu of its operators ([#316](https://github.com/alkanna/quarry/issues/316)) ([a4f0fc2](https://github.com/alkanna/quarry/commit/a4f0fc2443525457e56a000cba565df05d126978))
* state and actions in an egui-free quarry-core crate, the UI changes state only through actions ([#312](https://github.com/alkanna/quarry/issues/312)) ([3a2eb42](https://github.com/alkanna/quarry/commit/3a2eb42e4a20436a67746dd75657edd0e602937e))


### Bug Fixes

* editing a SQL cell no longer shifts the rows below it, and a narrow cell shows its whole value ([#314](https://github.com/alkanna/quarry/issues/314)) ([59f9b91](https://github.com/alkanna/quarry/commit/59f9b91eeb77f64a040c4a4dec1620cfcfd412bc))
* Rules mode reads MySQL and MariaDB double-quoted strings, so such a WHERE switches back to rules ([#315](https://github.com/alkanna/quarry/issues/315)) ([a970fba](https://github.com/alkanna/quarry/commit/a970fba1c541e2dc2ff82d5f2a195417d083dbf7))

## [0.60.1](https://github.com/alkanna/quarry/compare/v0.60.0...v0.60.1) (2026-11-20)


### Bug Fixes

* form labels no longer wrap mid word, agent connection rows stay clear of their access picker, and dropdowns in raised windows reopen on top ([#308](https://github.com/alkanna/quarry/issues/308)) ([36177cf](https://github.com/alkanna/quarry/commit/36177cf9f2dea5bfe9f90417a83670c680648f2f))

## [0.60.0](https://github.com/alkanna/quarry/compare/v0.59.0...v0.60.0) (2026-11-20)


### Features

* code editors outline matching brackets, and Format lays out Shell scripts, pipelines and JSON (Shift+Alt+F) ([#307](https://github.com/alkanna/quarry/issues/307)) ([42ba990](https://github.com/alkanna/quarry/commit/42ba9901613322738213f69f010f3a82fb5860d7))
* snippet values in Mongo Shell scripts and Documents queries, from Cmd+K or in their tab ([#305](https://github.com/alkanna/quarry/issues/305)) ([6bf8ce5](https://github.com/alkanna/quarry/commit/6bf8ce52da624620a2bfe5d504211f2fd9343360))

## [0.59.0](https://github.com/alkanna/quarry/compare/v0.58.0...v0.59.0) (2026-11-20)


### Features

* agents open scripts in Shell tabs with attached connections, and reach every database of a PostgreSQL connection ([#302](https://github.com/alkanna/quarry/issues/302)) ([0cf402f](https://github.com/alkanna/quarry/commit/0cf402fa04f505e1309bbb14d8bc79842abefe37))

## [0.58.0](https://github.com/alkanna/quarry/compare/v0.57.0...v0.58.0) (2026-11-20)


### Features

* snippets with variables in Cmd+K and Query tabs ([#300](https://github.com/alkanna/quarry/issues/300)) ([43faa9f](https://github.com/alkanna/quarry/commit/43faa9f171f729f1ec43984a8e92b87c74e4a8b4))
* the filter operator picker searches by typing in its pill and writes the row's condition in its footer ([#299](https://github.com/alkanna/quarry/issues/299)) ([cfc852f](https://github.com/alkanna/quarry/commit/cfc852f1d75088dcdc7f3d7a3f0aae9ed6074bab))


### Bug Fixes

* Edit in Query opens a valid UPDATE, and one row is addressed with = ([#297](https://github.com/alkanna/quarry/issues/297)) ([57af67c](https://github.com/alkanna/quarry/commit/57af67cd920535d82c466cf76f7454d08e4f8ada))
* Esc on the suggestion list closes only the list and keeps the editor focused ([#296](https://github.com/alkanna/quarry/issues/296)) ([b07a857](https://github.com/alkanna/quarry/commit/b07a857d5102ac1447550691feca37eae425996f))
* SQL record JSON trees stay drawn when scrolled, fold on click and from the menu ([#293](https://github.com/alkanna/quarry/issues/293)) ([0791cfb](https://github.com/alkanna/quarry/commit/0791cfb66aa15069bd1c0d843208fb5477b304e9))
* the row menu says Filter to this row, or these N rows, apart from the cell's Filter to this value ([#298](https://github.com/alkanna/quarry/issues/298)) ([3fded71](https://github.com/alkanna/quarry/commit/3fded7102e112c172024e416ef309954e46940fb))

## [0.57.0](https://github.com/alkanna/quarry/compare/v0.56.0...v0.57.0) (2026-11-19)


### Features

* explain dialog with a node panel, linked findings, self cost and time ([#290](https://github.com/alkanna/quarry/issues/290)) ([6b45321](https://github.com/alkanna/quarry/commit/6b45321ffb347011f101bca73acf609c698cc466))
* explain finds what to fix, suggests indexes from the catalog, compares plans and tries indexes with HypoPG ([#292](https://github.com/alkanna/quarry/issues/292)) ([671a5ac](https://github.com/alkanna/quarry/commit/671a5ac94fabc1ca84f34de94539f9523625e075))


### Bug Fixes

* Move to folder shows no divider when there are no folders to list ([#288](https://github.com/alkanna/quarry/issues/288)) ([f23e0ce](https://github.com/alkanna/quarry/commit/f23e0ce49d8b8a66d709c77325b055e552229b40))
* rail folders reopen the way they were left at the next launch ([#286](https://github.com/alkanna/quarry/issues/286)) ([2f5daad](https://github.com/alkanna/quarry/commit/2f5daadc96188402f76df3ae5e40c15accb7553f))
* the Explain plan fills the dialog and long filters keep their indent when they wrap ([#289](https://github.com/alkanna/quarry/issues/289)) ([e86dc7a](https://github.com/alkanna/quarry/commit/e86dc7abca939db8f189b344f83d74e51087e687))
* the vim mode badge stays in view when the editor scrolls ([#291](https://github.com/alkanna/quarry/issues/291)) ([1677e56](https://github.com/alkanna/quarry/commit/1677e5606e02aa3711b56c76d6a8380f547eefa8))

## [0.56.0](https://github.com/alkanna/quarry/compare/v0.55.0...v0.56.0) (2026-11-18)


### Features

* Vim navigation in the grids, the record, lists and between panes ([#280](https://github.com/alkanna/quarry/issues/280)) ([d5f621b](https://github.com/alkanna/quarry/commit/d5f621b103b2a3c209219cd44092a831a958fab7))

## [0.55.0](https://github.com/alkanna/quarry/compare/v0.54.0...v0.55.0) (2026-11-17)


### Features

* Shell Run turns into Stop with the live run time, and a rerun keeps the last result dimmed ([#284](https://github.com/alkanna/quarry/issues/284)) ([73fd14e](https://github.com/alkanna/quarry/commit/73fd14e4bcbc26f8e0ec6b34f82ee3404f2d5ca1))
* updates show their progress in a header pill, and What's new reads as release notes ([#282](https://github.com/alkanna/quarry/issues/282)) ([982e89e](https://github.com/alkanna/quarry/commit/982e89e22b831c43d59a16ef1242749e6f16b92e))

## [0.54.0](https://github.com/alkanna/quarry/compare/v0.53.1...v0.54.0) (2026-11-17)


### Features

* **agents:** fenced $objectToArray and computed $getField in pipelines, OR groups in select_rows where ([#279](https://github.com/alkanna/quarry/issues/279)) ([8a8be5a](https://github.com/alkanna/quarry/commit/8a8be5a57f79181b1d82f3b98b572d11b6f41ddf))
* binary fields show and edit as Base64, Hex or UTF-8 without changing their bytes or subtype ([#271](https://github.com/alkanna/quarry/issues/271)) ([9da5960](https://github.com/alkanna/quarry/commit/9da59601d0c0f6450cf37eba38d0bcb28b8a6845))


### Bug Fixes

* **deps:** bump rust_xlsxwriter to 0.102 and zip to 9.6 for the zip read advisories ([#275](https://github.com/alkanna/quarry/issues/275)) ([10425cc](https://github.com/alkanna/quarry/commit/10425cc25672d56e651a5bbd0b434eb5dc9ef45d))
* Mongo Shell, Documents tab and connection fixes, with live UI tests ([#278](https://github.com/alkanna/quarry/issues/278)) ([27d5192](https://github.com/alkanna/quarry/commit/27d519207b2956c751452d44c3974d14e6993c11))
* Shell results come back as BSON documents up to 1 GB instead of one Extended JSON line ([#281](https://github.com/alkanna/quarry/issues/281)) ([dbd782f](https://github.com/alkanna/quarry/commit/dbd782f9bd249a9beaec89e30506508c2867635b))

## [0.53.1](https://github.com/alkanna/quarry/compare/v0.53.0...v0.53.1) (2026-11-16)


### Bug Fixes

* a Shell query on a stalled connection ends at the query timeout, and a result too big to show is refused with its size ([#274](https://github.com/alkanna/quarry/issues/274)) ([f62f2d7](https://github.com/alkanna/quarry/commit/f62f2d71f0b4903e97e53c09519240a20c3170ad))
* Open query in Shell carries the query options, and Shell results show the query time ([#272](https://github.com/alkanna/quarry/issues/272)) ([5fe1bc6](https://github.com/alkanna/quarry/commit/5fe1bc6983222d5cc6404a440c914aebdd2faf85))

## [0.53.0](https://github.com/alkanna/quarry/compare/v0.52.1...v0.53.0) (2026-11-16)


### Features

* Linux can use the header as title bar, switched in Settings &gt; Appearance ([#263](https://github.com/alkanna/quarry/issues/263)) ([18aa1c7](https://github.com/alkanna/quarry/commit/18aa1c79483995ecc6304632e34312793477e254))
* the memory tooltip breaks the total down by what holds it, with the system's own figures on every platform ([#270](https://github.com/alkanna/quarry/issues/270)) ([4550594](https://github.com/alkanna/quarry/commit/4550594211e6c8c81121827fec1605d91f083f2f))


### Bug Fixes

* a rail group with one open connection shows that tile instead of a closed folder ([#268](https://github.com/alkanna/quarry/issues/268)) ([50e4e6b](https://github.com/alkanna/quarry/commit/50e4e6bab5a45e2aae4e86e4581e641e33f00079))

## [0.52.1](https://github.com/alkanna/quarry/compare/v0.52.0...v0.52.1) (2026-11-16)


### Bug Fixes

* Tab opens the SQL record with the filter panel open, and an open JSON tree no longer makes the grid jump ([#266](https://github.com/alkanna/quarry/issues/266)) ([f2ca99d](https://github.com/alkanna/quarry/commit/f2ca99d99eb2c753a595e9d25f4732a92b4ba71f))

## [0.52.0](https://github.com/alkanna/quarry/compare/v0.51.0...v0.52.0) (2026-11-16)


### Features

* custom rail icons, a Manage tile, Excel export and safer script tabs ([#264](https://github.com/alkanna/quarry/issues/264)) ([f50828f](https://github.com/alkanna/quarry/commit/f50828f46565e530e2a154dddf732673d8ce6e99))

## [0.51.0](https://github.com/alkanna/quarry/compare/v0.50.0...v0.51.0) (2026-11-16)


### Features

* SQL filter rules group conditions in parentheses, like a AND (b OR c) ([#261](https://github.com/alkanna/quarry/issues/261)) ([f42ea38](https://github.com/alkanna/quarry/commit/f42ea3830e0ddb5441645dd51b7fc4bf44daf5bd))
* SQL filters are built in a panel of nested all, any and none groups with live row counts ([#262](https://github.com/alkanna/quarry/issues/262)) ([4e21cf1](https://github.com/alkanna/quarry/commit/4e21cf1ff1b72df4fa4d371359158e7e503780b5))
* SQL tables without a primary key can be edited through a unique key ([#259](https://github.com/alkanna/quarry/issues/259)) ([fe2e3a9](https://github.com/alkanna/quarry/commit/fe2e3a9d20ec3c824ffa6cf495c7e7f82fdef934))

## [0.50.0](https://github.com/alkanna/quarry/compare/v0.49.0...v0.50.0) (2026-11-16)


### Features

* Cloud SQL for MySQL instances can sign in with IAM, with the user cut at the @ as MySQL wants it ([#254](https://github.com/alkanna/quarry/issues/254)) ([d239ce9](https://github.com/alkanna/quarry/commit/d239ce924d21a9fc7503193bfa34a3aec3aba6b6))
* the library's scope control reads All and shares its row with the folder and menu buttons ([#255](https://github.com/alkanna/quarry/issues/255)) ([a2a67e7](https://github.com/alkanna/quarry/commit/a2a67e7e5e141e34bf280dd31c13c8e23dfc7d65))
* the SQL Query editor marks syntax errors and unknown names as you type ([#258](https://github.com/alkanna/quarry/issues/258)) ([a163b7e](https://github.com/alkanna/quarry/commit/a163b7e8e746cbb77cda6b49ca5ace81881304f7))


### Bug Fixes

* the breadcrumb pickers center their filter text and placeholder in the field ([#257](https://github.com/alkanna/quarry/issues/257)) ([a102be7](https://github.com/alkanna/quarry/commit/a102be70007cdc748508785c479a7c9ef9eb5a00))
* the Cloud SQL browser's gcloud account no longer overlaps the header's context line ([#253](https://github.com/alkanna/quarry/issues/253)) ([a5d3cb9](https://github.com/alkanna/quarry/commit/a5d3cb95ef2a36287719d8ba2180c98e8ab34334))
* the connection form's engine cards show the rail's engine logos instead of two-letter marks ([#252](https://github.com/alkanna/quarry/issues/252)) ([5eddd4d](https://github.com/alkanna/quarry/commit/5eddd4d59ce55c59592c7769c0670421a365ee57))
* the Explain plan's node column uses the dialog width instead of wrapping every word ([#250](https://github.com/alkanna/quarry/issues/250)) ([f9e4fde](https://github.com/alkanna/quarry/commit/f9e4fde78f99f8583af4b8245b32734c4cbc9b83))
* the Library menu leaves room for the tick of a checked item ([#256](https://github.com/alkanna/quarry/issues/256)) ([2b053b4](https://github.com/alkanna/quarry/commit/2b053b43a7eb99054f9e18d97d57cb5af0c74c4f))

## [0.49.0](https://github.com/alkanna/quarry/compare/v0.48.1...v0.49.0) (2026-11-15)


### Features

* the rail shows connections as app-icon tiles on group shelves ([#248](https://github.com/alkanna/quarry/issues/248)) ([0d34a56](https://github.com/alkanna/quarry/commit/0d34a565ad8b2a3a05eab5ed1a442dac4d0cfeae))

## [0.48.1](https://github.com/alkanna/quarry/compare/v0.48.0...v0.48.1) (2026-11-15)


### Bug Fixes

* the SQL Query toolbar no longer cuts the bottom edge off its buttons, and the Run menu shows no bare separator for an empty script ([#246](https://github.com/alkanna/quarry/issues/246)) ([7e85d71](https://github.com/alkanna/quarry/commit/7e85d7192da3f60933d0db4672919345382da7f3))

## [0.48.0](https://github.com/alkanna/quarry/compare/v0.47.0...v0.48.0) (2026-11-15)


### Features

* SOCKS5 proxy for SQL connections and a structured MongoDB connection form ([#240](https://github.com/alkanna/quarry/issues/240)) ([8a2e24f](https://github.com/alkanna/quarry/commit/8a2e24fd6f364bc505c8ca2a75205e7ed7fb9f3c))
* SQL column Update values, Server sizes and PostgreSQL counters, sidebar menu parity, typed PostgreSQL shell attachments ([#239](https://github.com/alkanna/quarry/issues/239)) ([0671bc8](https://github.com/alkanna/quarry/commit/0671bc84d30247474d8c76aef406c5c3a2f46e5d))
* SQL query help, PostgreSQL Info facts, Show the other row, RETURNING insertId, explain_sql for agents, animated explorer groups ([#236](https://github.com/alkanna/quarry/issues/236)) ([9e2f79b](https://github.com/alkanna/quarry/commit/9e2f79bfa98ab7a23f382b2b178e225897e1d763))
* table options, generated and invisible columns in Structure, and keys in the MySQL new-table builder ([#241](https://github.com/alkanna/quarry/issues/241)) ([55c250d](https://github.com/alkanna/quarry/commit/55c250dcf1b08c49a3c32aa5f894f6ffef51fb74))
* the rail lists open connections by name, tabs and the title bar say where they come from, and one query line and results bar for tables and collections ([#242](https://github.com/alkanna/quarry/issues/242)) ([f9836ca](https://github.com/alkanna/quarry/commit/f9836cafe0d959aee6c7ee5bfd19a45b04ed2004))


### Bug Fixes

* try the next SOCKS5 proxy address when one refuses the connect ([#244](https://github.com/alkanna/quarry/issues/244)) ([2f2a59d](https://github.com/alkanna/quarry/commit/2f2a59decf67f16023c19ddbe1e681bc0a8fa0ed))

## [0.47.0](https://github.com/alkanna/quarry/compare/v0.46.1...v0.47.0) (2026-11-14)


### Features

* SQL feature parity with MongoDB, parity bug fixes, and the window remembers its size ([#233](https://github.com/alkanna/quarry/issues/233)) ([a2c45f9](https://github.com/alkanna/quarry/commit/a2c45f96762593ebe15188dce4b0fc8e14d089ef))

## [0.46.1](https://github.com/alkanna/quarry/compare/v0.46.0...v0.46.1) (2026-11-14)


### Bug Fixes

* bugs from two full review passes across the app ([#230](https://github.com/alkanna/quarry/issues/230)) ([ec8def4](https://github.com/alkanna/quarry/commit/ec8def4b0a44707411fbcffc239a020b155bfcb3))
* PostgreSQL filter rules read back into rule chips ([#232](https://github.com/alkanna/quarry/issues/232)) ([f547d8d](https://github.com/alkanna/quarry/commit/f547d8dc4b2249425d50bbdcf996a25378487f73))

## [0.46.0](https://github.com/alkanna/quarry/compare/v0.45.0...v0.46.0) (2026-11-13)


### Features

* connection groups, a script library with linked folders, and drag and drop everywhere ([#228](https://github.com/alkanna/quarry/issues/228)) ([356f40a](https://github.com/alkanna/quarry/commit/356f40a7f5cec7d1efaba73f2a49af90a4ab80b8))

## [0.45.0](https://github.com/alkanna/quarry/compare/v0.44.0...v0.45.0) (2026-11-13)


### Features

* opt-in Vim motions in the code editors ([#223](https://github.com/alkanna/quarry/issues/223)) ([91f9681](https://github.com/alkanna/quarry/commit/91f9681051b7f2675b29e176ee635d3685c97dd4))
* the memory readout's tooltip shows where the memory is, by category ([#220](https://github.com/alkanna/quarry/issues/220)) ([29a5256](https://github.com/alkanna/quarry/commit/29a5256af773e526a134061b2127517ad819936a))
* the Run button's tip picks the statement to run, and Tab opens a Query result row as a record ([#226](https://github.com/alkanna/quarry/issues/226)) ([ceef429](https://github.com/alkanna/quarry/commit/ceef4290f43f2d76c05a9a8d9ff2ae19b2a141a5))


### Bug Fixes

* dialog footers stay one button high and keep the dialog's padding ([#224](https://github.com/alkanna/quarry/issues/224)) ([f910013](https://github.com/alkanna/quarry/commit/f91001350aeb775b880aa76c4762c908f6304fa8))
* macOS keeps every saved secret in one Keychain item, so a launch asks for access once ([#225](https://github.com/alkanna/quarry/issues/225)) ([af2de63](https://github.com/alkanna/quarry/commit/af2de631345d72992a8cafe6dc2e53a952b5da2d))

## [0.44.0](https://github.com/alkanna/quarry/compare/v0.43.0...v0.44.0) (2026-11-13)


### Features

* Ctrl+Space opens suggestions in query fields ([058bb34](https://github.com/alkanna/quarry/commit/058bb34a9ef01c9ad5649af8c31bb581d1ecce2f))
* dialogs get a header band, a recessed body with cards and a footer for their actions ([#219](https://github.com/alkanna/quarry/issues/219)) ([018fc5f](https://github.com/alkanna/quarry/commit/018fc5f212813f034f8c085a46109e2753092150))
* JSON values can be read as a folding tree in the full-value dialog and the large editor ([5e363d2](https://github.com/alkanna/quarry/commit/5e363d28d0a6f04bd682c0a3a5a0ff230f9fee8b))
* open any SQL value in full, even on a read-only connection ([ded9403](https://github.com/alkanna/quarry/commit/ded94037f3c47482395a391628d44c79d4e4282e))
* Tab shows the selected SQL row as a record that edits like the grid ([65c3604](https://github.com/alkanna/quarry/commit/65c3604d4c2158498a0afb6f3777c064b4095837))


### Bug Fixes

* Explain on a SQL time limit error runs EXPLAIN instead of saying Not connected ([#216](https://github.com/alkanna/quarry/issues/216)) ([8de7f7a](https://github.com/alkanna/quarry/commit/8de7f7a730f3664f4226f8aab69d357a706b8a4f))
* SQL suggestions list tables right after FROM and known values right after a comparison ([95dcf72](https://github.com/alkanna/quarry/commit/95dcf7222290b20091f9ae3c2e1c4ba8d81b3fb7))
* the query log keeps recording after a thread panics while holding it ([cdb8fcd](https://github.com/alkanna/quarry/commit/cdb8fcd1e07243c9ec738cbb0455d1fd393f61be))

## [0.43.0](https://github.com/alkanna/quarry/compare/v0.42.0...v0.43.0) (2026-11-13)


### Features

* AI agents can work with Quarry through a built-in MCP server ([#215](https://github.com/alkanna/quarry/issues/215)) ([0fac1e0](https://github.com/alkanna/quarry/commit/0fac1e06a006a1e2c1a80296b6453c578aea16cd))
* column Data actions on MySQL and PostgreSQL tables ([#212](https://github.com/alkanna/quarry/issues/212)) ([d718164](https://github.com/alkanna/quarry/commit/d718164fd66c8ed00bf30f7f6c58dd6fe1b16235))


### Bug Fixes

* lock scrolling only when a swipe starts straight, and let go when it turns ([#213](https://github.com/alkanna/quarry/issues/213)) ([91508eb](https://github.com/alkanna/quarry/commit/91508ebd48109b95c51fd1ec3372978bab074512))
* pick the scroll axis once per gesture so the lock stops fighting the swipe ([#210](https://github.com/alkanna/quarry/issues/210)) ([4581172](https://github.com/alkanna/quarry/commit/4581172f1be50b5178acb6af3e3c425ec6d33eb2))
* space the theme title from its note in Settings ([#214](https://github.com/alkanna/quarry/issues/214)) ([cfa3b8a](https://github.com/alkanna/quarry/commit/cfa3b8aa4a9617538195f5f6ac485531a28a24ff))

## [0.42.0](https://github.com/alkanna/quarry/compare/v0.41.0...v0.42.0) (2026-11-12)


### Features

* an accent override, five new themes and the Catppuccin flavors ([#206](https://github.com/alkanna/quarry/issues/206)) ([570f23c](https://github.com/alkanna/quarry/commit/570f23cd0eb9ba6db08c10536649b90599c5197f))
* open collections in the current tab like a browser, new tabs on request ([#208](https://github.com/alkanna/quarry/issues/208)) ([811500f](https://github.com/alkanna/quarry/commit/811500ff04ae80786a8e48c1761e6e0b313494a1))


### Bug Fixes

* rank exact and prefix SQL completions above loose column matches ([#205](https://github.com/alkanna/quarry/issues/205)) ([8aadaa5](https://github.com/alkanna/quarry/commit/8aadaa5f905d19edc5f122a925a874b594fccbc3))

## [0.41.0](https://github.com/alkanna/quarry/compare/v0.40.0...v0.41.0) (2026-11-12)


### Features

* keep each scroll gesture on one axis, on by default ([#203](https://github.com/alkanna/quarry/issues/203)) ([9c75ce8](https://github.com/alkanna/quarry/commit/9c75ce86ffb87d7b58ccd26afae807323f0952b3))

## [0.40.0](https://github.com/alkanna/quarry/compare/v0.39.2...v0.40.0) (2026-11-12)


### Features

* more themes, a theme picker and a data font choice ([#200](https://github.com/alkanna/quarry/issues/200)) ([77738b9](https://github.com/alkanna/quarry/commit/77738b92e55aacf6e70fae22576da0250c5b532c))

## [0.39.2](https://github.com/alkanna/quarry/compare/v0.39.1...v0.39.2) (2026-11-12)


### Bug Fixes

* save the cell editor only on a click outside or Enter and Tab ([#198](https://github.com/alkanna/quarry/issues/198)) ([8acfc43](https://github.com/alkanna/quarry/commit/8acfc435cbf87ecdc61ccbe2343d842bf573eb24))

## [0.39.1](https://github.com/alkanna/quarry/compare/v0.39.0...v0.39.1) (2026-11-12)


### Bug Fixes

* keep the calendar open on clicks and add a month and year chooser ([#196](https://github.com/alkanna/quarry/issues/196)) ([179f6cf](https://github.com/alkanna/quarry/commit/179f6cff715aaccd5445310f549414baccb067b9))

## [0.39.0](https://github.com/alkanna/quarry/compare/v0.38.0...v0.39.0) (2026-11-12)


### Features

* type-aware helpers for inline value editing ([#195](https://github.com/alkanna/quarry/issues/195)) ([e42b26a](https://github.com/alkanna/quarry/commit/e42b26aef2244a66146baadccc30dbbbcda94cc4))


### Bug Fixes

* clearer message when editing a primary key cell ([#192](https://github.com/alkanna/quarry/issues/192)) ([a094832](https://github.com/alkanna/quarry/commit/a09483287f3a00202adea6a564c40bc99cd7576c))
* stop the privilege popover title from stretching when it wraps ([#194](https://github.com/alkanna/quarry/issues/194)) ([f077616](https://github.com/alkanna/quarry/commit/f0776168f22d3b1a389485ff01e667a4a247a9f9))

## [0.38.0](https://github.com/alkanna/quarry/compare/v0.37.0...v0.38.0) (2026-11-12)


### Features

* check and highlight JSON in the large SQL editor, and fix two editor layout bugs ([#186](https://github.com/alkanna/quarry/issues/186)) ([a67b7cd](https://github.com/alkanna/quarry/commit/a67b7cd7ed6fb004fbf3e63add0b019f10f46e61))


### Bug Fixes

* cut long Cloud SQL instance names short so the IAM badge never covers the region ([#184](https://github.com/alkanna/quarry/issues/184)) ([c527ef9](https://github.com/alkanna/quarry/commit/c527ef9cae1a2af2b87a01a12eadb74732eecc5c))

## [0.37.0](https://github.com/alkanna/quarry/compare/v0.36.0...v0.37.0) (2026-11-12)


### Features

* edit long values in a dialog or a side panel, and make unquoted NULL mean null ([#183](https://github.com/alkanna/quarry/issues/183)) ([7bf0b6c](https://github.com/alkanna/quarry/commit/7bf0b6cf24f03e4b701957f18cf0b7836bf7e054))


### Bug Fixes

* no unused menu warning off macOS ([385a9aa](https://github.com/alkanna/quarry/commit/385a9aab0c8b8584f8cecf8fb23b34ea29a12895))

## [0.36.0](https://github.com/alkanna/quarry/compare/v0.35.0...v0.36.0) (2026-11-12)


### Features

* PostgreSQL v3 (Cloud SQL, server window, roles, client certificates, TLS) ([#180](https://github.com/alkanna/quarry/issues/180)) ([3d28096](https://github.com/alkanna/quarry/commit/3d280966ed5cf7d01a50df5117b23305f38e1294))

## [0.35.0](https://github.com/alkanna/quarry/compare/v0.34.0...v0.35.0) (2026-11-11)


### Features

* PostgreSQL v2 (structure, keys, triggers, import, dump, create and drop) ([#171](https://github.com/alkanna/quarry/issues/171)) ([9e10ac1](https://github.com/alkanna/quarry/commit/9e10ac1ca9d4eda7fb460e62dbecb59b2f3b83e9))

## [0.34.0](https://github.com/alkanna/quarry/compare/v0.33.0...v0.34.0) (2026-11-11)


### Features

* add PostgreSQL support ([#169](https://github.com/alkanna/quarry/issues/169)) ([57ac198](https://github.com/alkanna/quarry/commit/57ac198c825e10f784daf9e37e34e61093a19263))

## [0.33.0](https://github.com/alkanna/quarry/compare/v0.32.0...v0.33.0) (2026-11-10)


### Features

* redesign the tab list grouped by connection ([#168](https://github.com/alkanna/quarry/issues/168)) ([62522a5](https://github.com/alkanna/quarry/commit/62522a51cc93ee57cf27c7e9a46ad6bcd0e064b1))


### Bug Fixes

* draw toast borders in their tone color ([#166](https://github.com/alkanna/quarry/issues/166)) ([2c98f68](https://github.com/alkanna/quarry/commit/2c98f6872b2584d245d74f0b2b16f18865973ee8))

## [0.32.0](https://github.com/alkanna/quarry/compare/v0.31.0...v0.32.0) (2026-11-10)


### Features

* explain errors where they happen instead of in the status bar ([#162](https://github.com/alkanna/quarry/issues/162)) ([af5cb60](https://github.com/alkanna/quarry/commit/af5cb60762bda22bfa95f68dde594e20927cd588))
* redesign Settings with categories and add reading options ([#164](https://github.com/alkanna/quarry/issues/164)) ([36e5adf](https://github.com/alkanna/quarry/commit/36e5adfc4e43b89278334db055e0fe799289670a))

## [0.31.0](https://github.com/alkanna/quarry/compare/v0.30.0...v0.31.0) (2026-11-10)


### Features

* redesign the Packages, History, saved queries, Library and Columns popovers ([#161](https://github.com/alkanna/quarry/issues/161)) ([89200ca](https://github.com/alkanna/quarry/commit/89200caa26503b734c2dc50255f5c1574454f2ed))


### Bug Fixes

* align the SQL editor placeholder with its line number ([#159](https://github.com/alkanna/quarry/issues/159)) ([5bb3e9b](https://github.com/alkanna/quarry/commit/5bb3e9b9274611d4c518fdeb72aefed4c90a9fc0))

## [0.30.0](https://github.com/alkanna/quarry/compare/v0.29.1...v0.30.0) (2026-11-10)


### Features

* go back and forward through visited tabs with Cmd+[ and Cmd+] ([#156](https://github.com/alkanna/quarry/issues/156)) ([6d58399](https://github.com/alkanna/quarry/commit/6d58399b6da3cc65b39d6abb47fbfd26604b72ba))
* redesign the Cmd+K palette to search every connection and run commands ([#158](https://github.com/alkanna/quarry/issues/158)) ([1d4295e](https://github.com/alkanna/quarry/commit/1d4295e5459aa5fede748fc91d73add934542866))

## [0.29.1](https://github.com/alkanna/quarry/compare/v0.29.0...v0.29.1) (2026-11-10)


### Bug Fixes

* center painted labels on their real ink and draw the add chip plus in whole pixels ([#154](https://github.com/alkanna/quarry/issues/154)) ([ec5f300](https://github.com/alkanna/quarry/commit/ec5f300a85879712759b10ac558925e88c0e9e11))
* start the sidebar on the restored tab's connection ([#152](https://github.com/alkanna/quarry/issues/152)) ([5aae74f](https://github.com/alkanna/quarry/commit/5aae74fc4fc9f914b8bdffc1b48076dd3fe367ae))

## [0.29.0](https://github.com/alkanna/quarry/compare/v0.28.0...v0.29.0) (2026-11-10)


### Features

* engine logos in the rail and typed SQL value suggestions ([#149](https://github.com/alkanna/quarry/issues/149)) ([7c9e3c2](https://github.com/alkanna/quarry/commit/7c9e3c233ce378328962b81a6f7e12eb7c8c3d49))
* sign and notarize macOS builds with a Developer ID ([#151](https://github.com/alkanna/quarry/issues/151)) ([45ee0ee](https://github.com/alkanna/quarry/commit/45ee0ee1ec109a9b5c1ae73101a846114959f028))

## [0.28.0](https://github.com/alkanna/quarry/compare/v0.27.0...v0.28.0) (2026-11-10)


### Features

* MySQL and MariaDB support ([#147](https://github.com/alkanna/quarry/issues/147)) ([b0fc7c9](https://github.com/alkanna/quarry/commit/b0fc7c9438dec8d3ca140418ebf8f4a6ce3bb695))
* new app icon, a grid of stone blocks with one lifted out ([#146](https://github.com/alkanna/quarry/issues/146)) ([d3e2d97](https://github.com/alkanna/quarry/commit/d3e2d979619515b5a1f396350595b0277cce395e))


### Bug Fixes

* fall back to X11 on Linux when the Wayland client library is missing ([#145](https://github.com/alkanna/quarry/issues/145)) ([aae2e32](https://github.com/alkanna/quarry/commit/aae2e3211b79c6e080adeed8a207ea15033b757e))

## [0.27.0](https://github.com/alkanna/quarry/compare/v0.26.0...v0.27.0) (2026-11-09)


### Features

* duplicate a collection from the sidebar under a new name ([#143](https://github.com/alkanna/quarry/issues/143)) ([97e5d91](https://github.com/alkanna/quarry/commit/97e5d916f833736c9a4ce2f55a59eb308a323cb7))


### Bug Fixes

* schema row menu opens on right click, the field list scrolls sideways, and fields expand or collapse all at once ([#142](https://github.com/alkanna/quarry/issues/142)) ([f8f51dc](https://github.com/alkanna/quarry/commit/f8f51dc44479f3cd71382f0984e1923226c0b806))

## [0.26.0](https://github.com/alkanna/quarry/compare/v0.25.0...v0.26.0) (2026-11-09)


### Features

* schema merges name-keyed maps holding alike objects and lets a field be marked as a map ([#140](https://github.com/alkanna/quarry/issues/140)) ([e38d273](https://github.com/alkanna/quarry/commit/e38d27398c76d3eca875ce32c577bcf0db44b5ae))

## [0.25.0](https://github.com/alkanna/quarry/compare/v0.24.0...v0.25.0) (2026-11-09)


### Features

* schema view merges map keys into one row, nests fields under their parent and folds ([#138](https://github.com/alkanna/quarry/issues/138)) ([eff77a8](https://github.com/alkanna/quarry/commit/eff77a84c8483ec072faa858d7d9d6780005ccd3))
* shell suggests field values in queries, typed from each loaded collection for the TypeScript engine ([#139](https://github.com/alkanna/quarry/issues/139)) ([47f97a9](https://github.com/alkanna/quarry/commit/47f97a9811b6d0757d215b9baad524989785aa77))


### Bug Fixes

* keep the unsaved changes bar of an inline document inside the visible table area ([#136](https://github.com/alkanna/quarry/issues/136)) ([e8c8efe](https://github.com/alkanna/quarry/commit/e8c8efece2ec8ce3828bca937a0ddd75e80dd194))

## [0.24.0](https://github.com/alkanna/quarry/compare/v0.23.0...v0.24.0) (2026-11-08)


### Features

* find bar with option chips, hint and collation, index marks and page size ([#134](https://github.com/alkanna/quarry/issues/134)) ([f2ff900](https://github.com/alkanna/quarry/commit/f2ff90051821849cd85a3ffc67139ce0d316f316))

## [0.23.0](https://github.com/alkanna/quarry/compare/v0.22.0...v0.23.0) (2026-11-08)


### Features

* hide the server line in the status bar by default, with a setting to show it ([#132](https://github.com/alkanna/quarry/issues/132)) ([bdaf4f4](https://github.com/alkanna/quarry/commit/bdaf4f4991e9137bb5a42e7e3820095e2ae4e5d1))

## [0.22.0](https://github.com/alkanna/quarry/compare/v0.21.0...v0.22.0) (2026-11-08)


### Features

* new Workbench dark and Paper light themes with an IDE-style layout ([#130](https://github.com/alkanna/quarry/issues/130)) ([ad26de4](https://github.com/alkanna/quarry/commit/ad26de4e2ca2b1894d77b977e78f0c2effc159ae))

## [0.21.0](https://github.com/alkanna/quarry/compare/v0.20.0...v0.21.0) (2026-11-08)


### Features

* encrypt the Query value suggestion cache at rest ([#128](https://github.com/alkanna/quarry/issues/128)) ([22dc0e3](https://github.com/alkanna/quarry/commit/22dc0e3421dafc7cd63fb104e2a7ab18ca7a92a3))

## [0.20.0](https://github.com/alkanna/quarry/compare/v0.19.0...v0.20.0) (2026-11-08)


### Features

* Query box suggests values from the whole collection, with type-ahead ([#127](https://github.com/alkanna/quarry/issues/127)) ([7f4f892](https://github.com/alkanna/quarry/commit/7f4f89258fbb81acc331ecd838e7d6edcc67043b))
* Schema analysis can read the last 1,000, 10,000 or 100,000 documents ([#125](https://github.com/alkanna/quarry/issues/125)) ([df7bf14](https://github.com/alkanna/quarry/commit/df7bf14e98d66c214886e614c8e9c5754202ac6d))


### Bug Fixes

* Aggregate stage previews show their sample when counting times out ([#123](https://github.com/alkanna/quarry/issues/123)) ([4b32ff8](https://github.com/alkanna/quarry/commit/4b32ff8abb597f5e27ec1775044d72d22f0f6fe7))
* Query box accepts dotted keys without quotes ([#126](https://github.com/alkanna/quarry/issues/126)) ([3651cdd](https://github.com/alkanna/quarry/commit/3651cddb5c4c4648baa8ab8ae5265a4ee2bd89e6))

## [0.19.0](https://github.com/alkanna/quarry/compare/v0.18.2...v0.19.0) (2026-11-08)


### Features

* memory and CPU readouts in the status bar, steadier frame rate ([#121](https://github.com/alkanna/quarry/issues/121)) ([89d0b9f](https://github.com/alkanna/quarry/commit/89d0b9f61bac50d294bda7d04571865e35b08dac))


### Performance Improvements

* keep Shell result documents once, as BSON bytes ([#122](https://github.com/alkanna/quarry/issues/122)) ([7515b16](https://github.com/alkanna/quarry/commit/7515b16478217c0088516a0983d75512efd9a589))
* read related-document ids from BSON bytes instead of decoding the page ([#119](https://github.com/alkanna/quarry/issues/119)) ([fedbaab](https://github.com/alkanna/quarry/commit/fedbaabfccfc686f85bf1c34bd5ba72e9444d434))

## [0.18.2](https://github.com/alkanna/quarry/compare/v0.18.1...v0.18.2) (2026-11-08)


### Bug Fixes

* never decode a whole page at once, so its memory is not kept ([#115](https://github.com/alkanna/quarry/issues/115)) ([8ff7385](https://github.com/alkanna/quarry/commit/8ff7385607894774cdb2118738d31103316a911b))


### Performance Improvements

* keep Aggregate results and Watch events as BSON bytes ([#118](https://github.com/alkanna/quarry/issues/118)) ([081f8ed](https://github.com/alkanna/quarry/commit/081f8edddd2c81eeb64d5b2636a31f71081e6318))

## [0.18.1](https://github.com/alkanna/quarry/compare/v0.18.0...v0.18.1) (2026-11-08)


### Performance Improvements

* keep the Documents view's pages as BSON bytes to cut memory ([#113](https://github.com/alkanna/quarry/issues/113)) ([46a9370](https://github.com/alkanna/quarry/commit/46a9370075aed0630e742b658cb0de5a53c62392))

## [0.18.0](https://github.com/alkanna/quarry/compare/v0.17.1...v0.18.0) (2026-11-08)


### Features

* indexes as table rows with a full New index dialog ([#110](https://github.com/alkanna/quarry/issues/110)) ([ee2fc02](https://github.com/alkanna/quarry/commit/ee2fc02f534fe94a5d0523ba1012d2f4e772f741))
* Server window with health, replica set and running operations ([#111](https://github.com/alkanna/quarry/issues/111)) ([be39a7d](https://github.com/alkanna/quarry/commit/be39a7d7c2fb696d7b30631c0ecb1c82978c841d))
* Watch view that streams a collection's changes as they happen ([#112](https://github.com/alkanna/quarry/issues/112)) ([b2b15e8](https://github.com/alkanna/quarry/commit/b2b15e869fdc743a600330d4e18ad409df6afa0e))


### Bug Fixes

* index usage stats refused by the server no longer fail the Indexes view ([#104](https://github.com/alkanna/quarry/issues/104)) ([3f426c0](https://github.com/alkanna/quarry/commit/3f426c0e925870b84356f0e9435bcac60383ef56))
* keep bulk renames and drafts from touching data they should not ([#109](https://github.com/alkanna/quarry/issues/109)) ([56f4888](https://github.com/alkanna/quarry/commit/56f48887d7918ecd40c9ac1883db02d114041dab))
* Users and roles fits on screen and works for users who may not list everyone ([#107](https://github.com/alkanna/quarry/issues/107)) ([0b89f64](https://github.com/alkanna/quarry/commit/0b89f6431db38e331d997ef831a2b53bb2fdf81a))
* what's new after an update covers every release since the last run ([#106](https://github.com/alkanna/quarry/issues/106)) ([e3ee104](https://github.com/alkanna/quarry/commit/e3ee10441ab407c5baf6ce9537f3efa0f46a4aab))

## [0.17.1](https://github.com/alkanna/quarry/compare/v0.17.0...v0.17.1) (2026-11-07)


### Bug Fixes

* open documents without an _id keep their own field fold state ([#102](https://github.com/alkanna/quarry/issues/102)) ([b040a22](https://github.com/alkanna/quarry/commit/b040a22b7e2fda3a706c517ccab6bf222de6ec62))

## [0.17.0](https://github.com/alkanna/quarry/compare/v0.16.0...v0.17.0) (2026-11-07)


### Features

* query value shortcuts, field value suggestions, query help and page jumping ([#100](https://github.com/alkanna/quarry/issues/100)) ([50eb9b8](https://github.com/alkanna/quarry/commit/50eb9b81bc79a6556eeb20682fb28a1fa710ffdb))

## [0.16.0](https://github.com/alkanna/quarry/compare/v0.15.0...v0.16.0) (2026-11-07)


### Features

* paged compare results in the shared table, rows read where each view keeps them ([#98](https://github.com/alkanna/quarry/issues/98)) ([77441fd](https://github.com/alkanna/quarry/commit/77441fd1a9b8b8d1cf4c48ecd0abad65b4d5466d))

## [0.15.0](https://github.com/alkanna/quarry/compare/v0.14.0...v0.15.0) (2026-11-07)


### Features

* shell editor intelligence from the tsrs language server, IDE-style suggestion list and column stats for dates ([#96](https://github.com/alkanna/quarry/issues/96)) ([7a5e977](https://github.com/alkanna/quarry/commit/7a5e9777d87cf4c7b35075f44a57988b38bc8fb1))

## [0.14.0](https://github.com/alkanna/quarry/compare/v0.13.0...v0.14.0) (2026-11-07)


### Features

* column header popover with sort, alignment, widths, data actions and shell writes ([#94](https://github.com/alkanna/quarry/issues/94)) ([22d5edd](https://github.com/alkanna/quarry/commit/22d5edd048f6209537d09226c2a91f6dcc3433d3))

## [0.13.0](https://github.com/alkanna/quarry/compare/v0.12.0...v0.13.0) (2026-11-07)


### Features

* attached tab strip with overflow list, centered text and hand cursors ([#92](https://github.com/alkanna/quarry/issues/92)) ([99d5c42](https://github.com/alkanna/quarry/commit/99d5c42441a1f9d80b2235c8af4a4926c5178ea8))

## [0.12.0](https://github.com/alkanna/quarry/compare/v0.11.2...v0.12.0) (2026-11-07)


### Features

* consistent type scale, buttons and icons, and a steadier query log ([#89](https://github.com/alkanna/quarry/issues/89)) ([c60d2aa](https://github.com/alkanna/quarry/commit/c60d2aabbaad43e7de28327d5bcf06f1c7977d10))
* tag connections and polish the connection picker and dialog ([#86](https://github.com/alkanna/quarry/issues/86)) ([fefcc65](https://github.com/alkanna/quarry/commit/fefcc65a64e9d22dec02de0723e778af486d902f))


### Bug Fixes

* make Expand recursively, Expand all and Collapse all work again ([#85](https://github.com/alkanna/quarry/issues/85)) ([90dd533](https://github.com/alkanna/quarry/commit/90dd533a30e901734fa0be3d1438ef981c7be9dd))

## [0.11.2](https://github.com/alkanna/quarry/compare/v0.11.1...v0.11.2) (2026-11-06)


### Bug Fixes

* open document rows with their nested fields collapsed ([#83](https://github.com/alkanna/quarry/issues/83)) ([cda7e26](https://github.com/alkanna/quarry/commit/cda7e26abca6facdef6813c3c83ba1c1c5e85c44))

## [0.11.1](https://github.com/alkanna/quarry/compare/v0.11.0...v0.11.1) (2026-11-06)


### Bug Fixes

* ask before running shell code that uses $merge ([#77](https://github.com/alkanna/quarry/issues/77)) ([d6036a3](https://github.com/alkanna/quarry/commit/d6036a3cf52b2ed4933efa3c91ff887ac6bcc22b))
* count and undo documents inserted before a failed import batch ([#66](https://github.com/alkanna/quarry/issues/66)) ([dddd92a](https://github.com/alkanna/quarry/commit/dddd92a3234010f738ce52a94a1f90f21280923e))
* delete a document with unsaved edits against its stored version ([#63](https://github.com/alkanna/quarry/issues/63)) ([3284682](https://github.com/alkanna/quarry/commit/3284682dfb331794f2fc7de456554a6fd691dd7e))
* drain shell stderr while it runs and let stop cancel bun install ([#70](https://github.com/alkanna/quarry/issues/70)) ([50e4cba](https://github.com/alkanna/quarry/commit/50e4cba628cbe6a1efd42cfeb5f6db474a7ca9de))
* drop the compare result when the target changes ([#60](https://github.com/alkanna/quarry/issues/60)) ([0c8d638](https://github.com/alkanna/quarry/commit/0c8d63809e16091008d9b4b8b1650727dd2c0638))
* handle accented header words in csv camel case ([#58](https://github.com/alkanna/quarry/issues/58)) ([6700ee7](https://github.com/alkanna/quarry/commit/6700ee7f990d26713f023a5fe2f864f2f64c7175))
* keep each tab's documents when a reference opens a new tab ([#59](https://github.com/alkanna/quarry/issues/59)) ([3408208](https://github.com/alkanna/quarry/commit/340820877fb93418da0996dca391929c08de2cd2))
* keep the implicit auth database when restoring ([#65](https://github.com/alkanna/quarry/issues/65)) ([7e77ff6](https://github.com/alkanna/quarry/commit/7e77ff6074ee957b141788b3f648ee852219674b))
* keep the offline demo away from the keychain ([#67](https://github.com/alkanna/quarry/issues/67)) ([586d20a](https://github.com/alkanna/quarry/commit/586d20ad700b182fc8d1e8efb2f61f272b85b048))
* keep the other connections when one entry fails to parse ([#82](https://github.com/alkanna/quarry/issues/82)) ([21c61aa](https://github.com/alkanna/quarry/commit/21c61aa61f9368a91197adaf072f5652f9706866))
* keep the password out of mongodump and mongorestore arguments ([#62](https://github.com/alkanna/quarry/issues/62)) ([086b166](https://github.com/alkanna/quarry/commit/086b166136289e5d330da83940b85e8b7900c6fb))
* lock connections again when always allow writes is turned off ([#73](https://github.com/alkanna/quarry/issues/73)) ([7c11756](https://github.com/alkanna/quarry/commit/7c11756b7ada4d504398f42fa68bd4c4fbfb8ac4))
* make the toast's undo revert the save it describes ([#79](https://github.com/alkanna/quarry/issues/79)) ([fafae74](https://github.com/alkanna/quarry/commit/fafae7476474946e6525d1900e0effede864ca67))
* reject path-like and pinned shell package specs ([#76](https://github.com/alkanna/quarry/issues/76)) ([0b11f1c](https://github.com/alkanna/quarry/commit/0b11f1c3f7f5a5761c55b3cee2b6722f6c2cf436))
* reload the tab a write belongs to instead of the current one ([#74](https://github.com/alkanna/quarry/issues/74)) ([c5a7876](https://github.com/alkanna/quarry/commit/c5a787688964bc876c2b8c4f150224fb88b5217f))
* restart the updated binary on linux instead of the old copy ([#61](https://github.com/alkanna/quarry/issues/61)) ([2787227](https://github.com/alkanna/quarry/commit/2787227a8903ecd9896520d5a0b2df5490243835))
* save the last connection with the rest of the session ([#78](https://github.com/alkanna/quarry/issues/78)) ([fcdd32a](https://github.com/alkanna/quarry/commit/fcdd32af036b26b11df200c6f460008c728f04b8))
* **shell:** close read-only guard gaps for aggregation stages, admin commands and client writes ([#64](https://github.com/alkanna/quarry/issues/64)) ([6ff9168](https://github.com/alkanna/quarry/commit/6ff9168bc3da72cd607471f53c03a790011aa143))
* **shell:** reach collections named after reserved words through db.collection ([#71](https://github.com/alkanna/quarry/issues/71)) ([e82354e](https://github.com/alkanna/quarry/commit/e82354ecf9a7ed0f0728ee6533ee0e620538277f))
* show the shell or import row in the side panel, not an aggregate one ([#81](https://github.com/alkanna/quarry/issues/81)) ([d4b8fce](https://github.com/alkanna/quarry/commit/d4b8fce9a264b2d6ac7110c0077e4f65f4d4959a))
* stop field renames from overwriting a sibling ([#68](https://github.com/alkanna/quarry/issues/68)) ([8003128](https://github.com/alkanna/quarry/commit/8003128935c08acf37dc4f717c8d2610ea448608))
* suggest field names inside shell function bodies ([#75](https://github.com/alkanna/quarry/issues/75)) ([3a5f514](https://github.com/alkanna/quarry/commit/3a5f514aa79b79f0c1180a6ebe58fdd03f0dae16))
* verify the update archive against a published sha-256 checksum ([#69](https://github.com/alkanna/quarry/issues/69)) ([0520b84](https://github.com/alkanna/quarry/commit/0520b8471179f95390105018dd762ff05dc3329c))
* write settings files atomically ([#80](https://github.com/alkanna/quarry/issues/80)) ([94e4bcf](https://github.com/alkanna/quarry/commit/94e4bcf3f746921a24970de16a94663c1a3cb465))

## [0.11.0](https://github.com/alkanna/quarry/compare/v0.10.2...v0.11.0) (2026-11-06)


### Features

* column manager with drag and drop, pin icons, filter and path suggestions ([#54](https://github.com/alkanna/quarry/issues/54)) ([ac53a8b](https://github.com/alkanna/quarry/commit/ac53a8b0a2cbc9658ff12db6af1c0ba879dcc998))
* highlight toggles show their state in field and column menus ([#53](https://github.com/alkanna/quarry/issues/53)) ([dcc56ed](https://github.com/alkanna/quarry/commit/dcc56edfcec785456cc4f58a37fcf72a5efff0bb))
* native macOS menu bar with About panel and shortcuts ([#56](https://github.com/alkanna/quarry/issues/56)) ([7dcf1e2](https://github.com/alkanna/quarry/commit/7dcf1e28ff962631b7c70e07ca2ef1c5567dcf85))
* open several documents inline at once ([#52](https://github.com/alkanna/quarry/issues/52)) ([72b68de](https://github.com/alkanna/quarry/commit/72b68def5dd7abeeee3b94f3dbb5417a28ef3855))
* select several documents for bulk actions ([#51](https://github.com/alkanna/quarry/issues/51)) ([2994ae8](https://github.com/alkanna/quarry/commit/2994ae8bafef13f9eed27e95f0171426afd371a2))


### Bug Fixes

* aligned values, row hover and full-width cards in the document tree ([#50](https://github.com/alkanna/quarry/issues/50)) ([36808a7](https://github.com/alkanna/quarry/commit/36808a7d1d122b6caa12bac9fc78b2a1ca254889))
* single border around the sidebar and inspector ([#47](https://github.com/alkanna/quarry/issues/47)) ([6149bb6](https://github.com/alkanna/quarry/commit/6149bb61df8b472c268a7fc6583f18fa54ebea91))
* wrap the view bar and document header instead of overlapping ([#55](https://github.com/alkanna/quarry/issues/55)) ([2278812](https://github.com/alkanna/quarry/commit/227881229bed1b14f0e6b981aa2ea77ba0987199))


### Performance Improvements

* spinners stop redrawing behind other windows ([#48](https://github.com/alkanna/quarry/issues/48)) ([b5e468b](https://github.com/alkanna/quarry/commit/b5e468b5a9242ce07b25a8bffbff82628983936d))

## [0.10.2](https://github.com/alkanna/quarry/compare/v0.10.1...v0.10.2) (2026-11-05)


### Bug Fixes

* hover and press states on every interactive element ([#44](https://github.com/alkanna/quarry/issues/44)) ([be8bf9c](https://github.com/alkanna/quarry/commit/be8bf9caba9baaad3a6340dcc2690dfa8508a122))

## [0.10.1](https://github.com/alkanna/quarry/compare/v0.10.0...v0.10.1) (2026-11-05)


### Bug Fixes

* consistent buttons, cards and spacing across the app ([#42](https://github.com/alkanna/quarry/issues/42)) ([921ed2f](https://github.com/alkanna/quarry/commit/921ed2f0fa8a4f83b11d237ca9208b735f7971ee))

## [0.10.0](https://github.com/alkanna/quarry/compare/v0.9.0...v0.10.0) (2026-11-05)


### Features

* Cmd+F find in big text areas ([#37](https://github.com/alkanna/quarry/issues/37)) ([67d6b56](https://github.com/alkanna/quarry/commit/67d6b56ff83355a6448f02075c98174135198e2d))
* edit full document as JSON from the row menu ([#40](https://github.com/alkanna/quarry/issues/40)) ([afde42f](https://github.com/alkanna/quarry/commit/afde42f71ae86a02fdebfd74655d72a5ed3e8a33))
* light and dark themes ([#41](https://github.com/alkanna/quarry/issues/41)) ([c88157e](https://github.com/alkanna/quarry/commit/c88157eb9074cc6945473997b15b8ea970e51942))


### Bug Fixes

* rerun the edit after allowing writes ([#38](https://github.com/alkanna/quarry/issues/38)) ([fdf6422](https://github.com/alkanna/quarry/commit/fdf642236cb4a69151dd71556b3a397da42ceedd))

## [0.9.0](https://github.com/alkanna/quarry/compare/v0.8.0...v0.9.0) (2026-11-05)


### Features

* add a setting to always allow writes and save edits without a change preview ([#29](https://github.com/alkanna/quarry/issues/29)) ([ca86ed6](https://github.com/alkanna/quarry/commit/ca86ed64758fba3a43726e7212de3d522aa82cef))
* add date shortcuts like #last2months to queries and their autocomplete ([#30](https://github.com/alkanna/quarry/issues/30)) ([40a3967](https://github.com/alkanna/quarry/commit/40a3967f2a562d80f571271e7c77af02852b1201))
* add expand all, collapse all and expand recursively to the document tree menu ([#28](https://github.com/alkanna/quarry/issues/28)) ([38e077b](https://github.com/alkanna/quarry/commit/38e077b68b62e01827a0c6dec1848bee371604db))
* all date shortcuts and date autocomplete ([#33](https://github.com/alkanna/quarry/issues/33)) ([081cdbc](https://github.com/alkanna/quarry/commit/081cdbc5566a9a6dc6528b70f1a7bf768ea432d7))
* pipeline builder with per-stage previews ([#32](https://github.com/alkanna/quarry/issues/32)) ([504e261](https://github.com/alkanna/quarry/commit/504e261aaccc4976a80d95da9772fdecd30c3396))
* show big objects as their size in columns ([#34](https://github.com/alkanna/quarry/issues/34)) ([565c931](https://github.com/alkanna/quarry/commit/565c9314b7391fe34c26396c58c4335b06cddb8c))


### Bug Fixes

* group by and count, validator and settings scrolling ([#36](https://github.com/alkanna/quarry/issues/36)) ([3c31a76](https://github.com/alkanna/quarry/commit/3c31a76236db2b2174858af22637643b0015fc36))
* scrolling performance ([#35](https://github.com/alkanna/quarry/issues/35)) ([61c3c16](https://github.com/alkanna/quarry/commit/61c3c16b1f77a45492fa9772d19a0c70010d6945))

## [0.8.0](https://github.com/alkanna/quarry/compare/v0.7.1...v0.8.0) (2026-11-05)


### Features

* add a query log and fix loading states and error handling ([#26](https://github.com/alkanna/quarry/issues/26)) ([7930afd](https://github.com/alkanna/quarry/commit/7930afd595bf253b0ff57a39fd2bcd685c5ba19b))

## [0.7.1](https://github.com/alkanna/quarry/compare/v0.7.0...v0.7.1) (2026-11-05)


### Bug Fixes

* apply auto indent in the same frame and colour hex id strings as strings ([#24](https://github.com/alkanna/quarry/issues/24)) ([5a5d67b](https://github.com/alkanna/quarry/commit/5a5d67bb2d883fb1e541f4ca3e0409229b28d737))

## [0.7.0](https://github.com/alkanna/quarry/compare/v0.6.1...v0.7.0) (2026-11-05)


### Features

* install the MongoDB Database Tools when mongodump or mongorestore is missing ([#22](https://github.com/alkanna/quarry/issues/22)) ([17f82b9](https://github.com/alkanna/quarry/commit/17f82b9b566bff75ca073b7dd41cbc5ca028730b))

## [0.6.1](https://github.com/alkanna/quarry/compare/v0.6.0...v0.6.1) (2026-11-05)


### Bug Fixes

* scroll the Indexes view horizontally and vertically ([#20](https://github.com/alkanna/quarry/issues/20)) ([eeb705c](https://github.com/alkanna/quarry/commit/eeb705c946ea4f0935f0b607326b16934177d6e7))

## [0.6.0](https://github.com/alkanna/quarry/compare/v0.5.0...v0.6.0) (2026-11-05)


### Features

* copy a query or pipeline as driver code ([#17](https://github.com/alkanna/quarry/issues/17)) ([3064355](https://github.com/alkanna/quarry/commit/3064355b885a558c07f8f5e454cba2aa9bc88c38))
* explain plans for queries and pipelines ([#13](https://github.com/alkanna/quarry/issues/13)) ([85bf6f8](https://github.com/alkanna/quarry/commit/85bf6f8e3bba18a8d9210b6a410b88de4cd28d23))
* index usage, hide/unhide and suggestions in the Indexes view ([#14](https://github.com/alkanna/quarry/issues/14)) ([91fbf75](https://github.com/alkanna/quarry/commit/91fbf757b8f4d6847b82097e1e672a729f9c0ee3))
* keyboard shortcuts for reload, tabs, views, focus and paging, with a shortcut sheet ([#12](https://github.com/alkanna/quarry/issues/12)) ([b4b5079](https://github.com/alkanna/quarry/commit/b4b5079320f06ab16c0571499a2f4ee2f9be0c0a))
* multi-word palette matching and reveal the jump target in the tree ([#10](https://github.com/alkanna/quarry/issues/10)) ([a7ea07e](https://github.com/alkanna/quarry/commit/a7ea07e4ae24962b8f629b71809160948aa367af))
* preview aggregation output after each stage ([#16](https://github.com/alkanna/quarry/issues/16)) ([c704a4f](https://github.com/alkanna/quarry/commit/c704a4f6fe4fe953653847280313268dfb609ac4))
* right-click a property name for the field menu ([#11](https://github.com/alkanna/quarry/issues/11)) ([0d7ca11](https://github.com/alkanna/quarry/commit/0d7ca111dd13e1c616878a8886e857824462469f))
* update matching documents with a preview ([#15](https://github.com/alkanna/quarry/issues/15)) ([5ae6898](https://github.com/alkanna/quarry/commit/5ae68989909d9f0dcaafae8bd1102cd84e76269f))
* view, generate and apply collection validators ([#18](https://github.com/alkanna/quarry/issues/18)) ([91878e0](https://github.com/alkanna/quarry/commit/91878e0acda9de48bd111a9cd44491c08748a1b0))

## [0.5.0](https://github.com/alkanna/quarry/compare/v0.4.0...v0.5.0) (2026-11-04)


### Features

* highlight JSON in the full value and view definition dialogs ([#7](https://github.com/alkanna/quarry/issues/7)) ([59e8dc4](https://github.com/alkanna/quarry/commit/59e8dc4be77b36904b5babfe042830af1e78ffaa))
* reconnect to the last used connection at launch ([#6](https://github.com/alkanna/quarry/issues/6)) ([fe80057](https://github.com/alkanna/quarry/commit/fe80057e0373d84bc680da75c8fcd1a9e03e711c))

## [0.4.0](https://github.com/alkanna/quarry/compare/v0.3.0...v0.4.0) (2026-11-04)


### Features

* add a Cmd+K palette to jump to a connection, database or collec… ([#5](https://github.com/alkanna/quarry/issues/5)) ([ad482ea](https://github.com/alkanna/quarry/commit/ad482ea84873dadc33934ca3e78b08caa3dd9fd7))


### Bug Fixes

* **ci:** build releases without the target cache ([633e99f](https://github.com/alkanna/quarry/commit/633e99f2d4099b44eca4a39479842f1f28aa380e))

## [0.3.0](https://github.com/alkanna/quarry/compare/v0.2.0...v0.3.0) (2026-11-04)


### Features

* show what's new after an update ([#2](https://github.com/alkanna/quarry/issues/2)) ([1f244ce](https://github.com/alkanna/quarry/commit/1f244ced1ad67b027e5e48785905681cb67dcf62))

## [0.2.0](https://github.com/alkanna/quarry/compare/v0.1.0...v0.2.0) (2026-11-04)


### Features

* initial release of Quarry, a native MongoDB workbench ([beb2254](https://github.com/alkanna/quarry/commit/beb2254169ccd168168705c463eadf420b71690f))
