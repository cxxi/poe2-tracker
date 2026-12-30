# What's new

## 0.9.36

- Maps: The Well of Souls and the Monastery of the Keepers are camps, no longer counted as a boss or a map. Camp visits counted before (Hilda's Campsite, Ruins of Kingsmarch…) are removed from the total and the opened maps.

## 0.9.35

- Equipment: drag a piece onto another slot to swap them (rings, charms, weapons between set I and set II or between hands). Green outline if it fits, red otherwise.

## 0.9.34

- Jewels: the flavour text of a unique copied with Ctrl+Alt+C no longer counts as mods, even when it contains "to" or "Grants" (Pale Sovereign's Demand).

## 0.9.33

- Gear: an item's card shows its state below its mods, as in game: corrupted (in red), fractured item, mirrored, sanctified.
- Gear: each mod shows its origin in small text after it: fractured, desecrated or crafted.

## 0.9.32

- Route: the shark fin lesson (act 4) is picked by hand, since the game doesn't write it to its log. Click "to specify" at the end of the line, then Kaom (+30% armour, evasion and energy shield) or Rakiata. The choice counts in the stats.
- Stats: "if you haven't been Hit Recently" bonuses (evasion, energy shield, armour, life, mana) now count, as on the game's character sheet.
- Stats: "more" multipliers are applied after increased percentages, starting with Wind Dancer (+30% more evasion) when the gem is ticked. A total's breakdown shows them.

## 0.9.31

- Atlas: the Atlas tree loads again with 1.0. Its new nodes ("RedTowerNotable_", "WhiteStrongboxSmall3", "YellowBiomeMultichoice2"…) no longer start with "Atlas", so they were missing ("206 of 281"). The game log now counts them as Atlas passives, not as character passives.

## 0.9.30

- Route: the three Halls of the Dead tattoos (act 4) are picked by hand (the 1.0 game no longer writes them to its log): click "to specify" at the end of the line, then your 3 choices among +5% fire, cold, lightning or +5 strength, dexterity, intelligence. They count in resistances and attributes.
- Stats: a resistance malus ("-7% to Chaos Resistance") is now subtracted.

## 0.9.29

- Mapping: clicking the current map in the Mapping block reopens its big window if it was closed (as long as the map isn't completed).

## 0.9.28

- Maps: endgame camps are no longer tracked as maps (no timer, no map window): Hilda's Campsite, merchants' campsites, Ancient Gateway, Ruins of Kingsmarch, Caer Tarth, The Withered Willow (the boss of their sub-area isn't tracked separately yet). They count as a town: an open map stays open. Chayula's monastery and the Vaal ruins (temple) already did.

## 0.9.27

- Map end: the 1.0 "Map Completed" image template (text slightly smaller and higher than before) is added, taken from an in-game screenshot. The map end is seen again without waiting for OCR, which stays as a fallback.

## 0.9.26

- Stats: a resistance's colour (green or red against the build) compares the capped values. Fire at 75% (76%) against 75% (87.5%) in the build: green, since the margin above the cap changes nothing in game.
- Map end: detected again in 1.0. The "Map Completed" image no longer matched the tracker's template; the objective line is now also read by OCR, like the boss name. Once the boss is found, OCR only reads the line again when it changes on screen, to spare the CPU.

## 0.9.25

- Runes: a rune with the same effect on every item (attribute runes: Lesser Resolve Rune +6 Intelligence…) is again recognised on a weapon, a staff or an armour piece. Before, the socket looked empty or the effect unknown.

## 0.9.24

- Passives: fix for 0.9.23. A passive the build lists both without a set and in one set is specific to that set only if no shared passive or passive of the other set needs it to stay connected to the start; otherwise it stays shared. In game, each set's tree must stay in one piece: 0.9.23 broke paths (travel passives marked set I or II).

## 0.9.23

- Passives: attribute passives (+5 Strength, Dexterity or Intelligence) specific to weapon set I or II are again ringed with their set's colour, like the others. Mobalytics also lists them without a set, so the tracker took them for shared passives. They now count in the right set's stats too.

## 0.9.22

- Route: the permanent rewards of acts 5 and 6 are in. Act 5: +5% life (Mysterious Vial, Cisterns), +40 Spirit (Gemcrust Skull, Blighted Crypt), +2 passive points from Thrax (Grand Arena) and from Armando (Den of Pleasure). Act 6: +2 points from Oriana and from The Beast. The Spirit and life count in the stats.

## 0.9.21

- 1.0 six-act campaign: acts 5 and 6 are tracked as acts (before, act 5 was taken for the interludes and act 6 for the endgame). Resistance penalty: -40% in act 5, -50% in act 6, -60% in the endgame. A character already in the endgame stays there. The interlude rewards, which no longer exist, are removed from the route; those of acts 5 and 6 are not there yet.

## 0.9.20

- Ctrl+Alt+C: the item goes into the slot whose detail is open (click on the slot), whatever it holds. Otherwise, for a ring, a charm or a weapon that can also go in the off hand (dual daggers…), a window shows the possible slots with what they hold: a click chooses, Esc cancels. The tracker no longer guesses which slot to replace. A rare item already tracked, with the exact same text line by line, is moved to the chosen slot; two identical normal items (two daggers of the same base) can be tracked side by side.

## 0.9.19

- Window: it can be maximized or made fullscreen again on a small scaled screen (1920×1200 laptop at 125%). Its minimum size adapts to the screen it is on, and a window larger than the screen is brought back inside at launch.
- Gems: the new 1.0 gems (Blade of Night, Viper Strike, Shadow Assault, Eclipse…) show their description in tooltips again. RePoE data (gems, runes, bases and mods) now refreshes daily instead of weekly.

## 0.9.18

- Passives: edit mode can **add** passives again on the 1.0 tree. Some class starts (Monk included) don't declare the link to their first passive there: the tree was no longer seen as connected to the start, and every addition was refused.

## 0.9.17

- Character level: it follows again after ascending when the ascendancy name has several words (Acolyte of Chayula, Smith of Kitava, Disciple of Varashta…). The 1.0 Duelist and Shadow starting attributes are counted.

## 0.9.16

- **1.0** icons: the 1.0 tree's passive icons show again, and the new gems (Viper Strike, Ethereal Knives, Blade of Night…) get their name and icon. Path of Building and RePoE data now refresh daily instead of weekly, to keep up with patches.

## 0.9.15

- Gear: **dual wielding**. Ctrl+Alt+C on a second dagger (claw, one-handed sword, axe or mace, flail, spear) puts it in the off hand instead of replacing the main hand; with both hands taken, the weapon with the lower DPS is replaced. With a shield or focus, nothing changes. Ctrl+C also compares such a weapon to each hand.

## 0.9.14

- **1.0** passive tree: names, positions and the new ascendancies (Infiltrator, Master at Arms, Knight, Assassin) come from Path of Building's new tree, with the game ids taken from Maxroll. Maxroll builds still in preview are read on the 1.0 tree.

## 0.9.13

- Builds: import from **Maxroll**, with the planner link (`maxroll.gg/poe2/planner/…`) or a guide page. Each skill step becomes a build step (the campaign by level ranges or by acts, the other tabs as endgame variants), with its passives, targeted gear (readable mods, named uniques) and runes. A newer version on Maxroll is flagged as for Mobalytics. 1.0 preview builds import too; their new gems keep their temporary id until Maxroll switches to the real data.

## 0.9.12

- Equipment: a global comparison button, at the right end of the tab row. On hover, every mod of the worn gear, added up, next to those of the gear the build recommends, with the usual colours (reached, partial, missing). On click, a slot-by-slot overview: the worn piece, its score, its targeted lines and the recommended piece. Clicking a slot opens its detailed comparison.

## 0.9.11

- Menu: "Check for updates", to look for one right away without waiting for the automatic check.
- Map window: it no longer opens when the app starts during a map already in progress (tracking stays at the bottom left).

## 0.9.10

- Equipment: body armour sockets sit side by side, as in game.
- Shop, history: sorted from most recent to oldest (clicking "was listed for" or "price" still sorts by that column).

## 0.9.9

- Logging back into your hideout or town after quitting elsewhere (from a map, or a teammate's hideout): the character was no longer recognized, and no map was tracked until the next level. It's now the last endgame character played.
- Tree, socketed jewel picker: the jewel cards no longer overlap.

## 0.9.8

- Group maps: a teammate who is already in the map when you enter it is now recognized (the game only logs arrivals). To find them, a map played alone is sent to the server on entry, then once a minute.

## 0.9.7

- Group maps, synced through the poe2-tracker server ("Group maps" setting, on by default):
  - the timer is the group's: it only stops when nobody is in the map;
  - each player's deaths, returns and time, who opened the map, its waystone and its boss;
  - the map end or the boss seen by a teammate counts for everyone;
  - only players who were in the same map can see it, and nothing is sent when you play alone.
- Large window for the current map: it opens when you enter a map (or when a teammate opens one) and closes on its own at the end. Once closed, tracking stays at the bottom left. "Map window" setting.
- Equipment: the slot updated by Ctrl+Alt+C lights up for a moment, even if the item didn't change.
- Empty equipment slots no longer show their name (it stays in the tooltip).

## 0.9.6

- New Shop tab: your listings on the trade site (searched by your seller account).
  - Listed: for how long, at what price (and how it changed), the total asked; sort by time or price; the item's card on hover, its diagnosis on click.
  - To sort: listings that disappeared, sold or removed (the site doesn't say which): two buttons to tell. A badge on the tab and a line in the activity feed point them out.
  - History: sales (price in green) and removals, to filter or search; a click changes the state.
  - Read again on its own (every 15 minutes by default) or with "Refresh": settings Diagnosis and prices, Shop.
  - Items marked "sold" are sent to the poe2-tracker server ("Share my sales" setting), for better estimates later.
- Estimates: your own listings no longer count among the comparable listings.
- Path of Exile account (Name#1234) asked on first launch; your public profile link becomes your account's.
- Mobalytics builds: a new version on the site is pointed out by a green button at the top of the app (a click downloads it); the version date in the build manager. "New build versions" setting.
- Settings sorted in categories, easier to read.

## 0.9.5

- Stats closer to the game:
  - catalysed jewellery: mods boosted by quality ("10% Increased") count their real value;
  - "+1% to Maximum Fire Resistance" and other maximum resistances raise the cap (76% instead of 75%);
  - "increased Energy Shield / Armour / Evasion from Equipped Body Armour" applies to the body armour only, instead of being ignored.
- Public profile: a piece tracked in game (Ctrl+Alt+C) is sent to the server right away, without waiting for the 30-second sync.
- Exported profile: the number of attribute passives whose attribute is assumed (not chosen in the app) is shown.

## 0.9.4

- Screen reading only in maps and logbooks: no more captures in boss arenas, trials and hideouts.
- Area without an objectives panel (never seen in about a minute): capture stops until the next area.

## 0.9.3

- Expedition logbooks: no boss to read (their objective: place the explosives), only the map completion is watched.
- An objective that isn't a boss is no longer read for the whole map: reading stops after about 25 seconds.

## 0.9.2

- Fairer "towards the build" score: each targeted mod weighs what its value is worth (two spell levels count far more than some life and dexterity), instead of all counting the same.
- Mods not targeted on the piece but that the build looks for elsewhere (resistances, mana, attributes…) count too, for half their worth.

## 0.9.1

- The map timer stops (in green) once the map is completed.
- Much lighter screen reading, so the game no longer stutters: one capture every 3 seconds, only the objectives panel strip once found, and nothing once the map is completed.

## 0.9.0

- Map completion: inside a map, the app reads the objectives panel on the right of the game screen. "Map Completed" marks it done, with its time; ✔ in the history, time and boss on hover, two more columns in the export.
- Map boss: its name is read on screen (OCR) as soon as the objective shows, corrected against the game's monster names, then kept for that map. "Screen reading" setting to turn the capture off.
- App log, `poe2-tracker.log` ("Open the log" button in the settings): startups, warnings, errors and crashes.
- "Send errors" (settings, off by default): warnings, errors and crashes sent to the poe2-tracker server so they can be fixed, along with the bosses read, shared so a known map isn't read again.
- One-click update: the app restarts by itself once the new version is installed.

## 0.8.0

- Public profile (settings, off by default): your character, the same content as the export, sent to the poe2-tracker server when it changes (at most every 30 seconds). The settings give its public link, the export in Markdown always up to date, to give to an AI or a friend. Unticked: the profile is removed from the server.

## 0.7.0

- Edit mode, button at the top right of Skills, Passives and Atlas: a golden frame around the panel while it is on; switching tabs leaves it.
- Skills: the build's gems are greyed out until you mark yours. In Edit mode, a click on a skill or a support turns it on or off; a support turned on turns its skill on. A banner invites you to do it while nothing is marked.
- Atlas: in Edit mode, a click allocates or removes a passive. Only a passive linked to an allocated one, and never a removal that would cut the tree; green or red ring on hover, with the reason.
- Passives: in Edit mode, the same logic, set by set. The weapon set bar becomes the brush (shared, set I, set II): a click allocates the passive in that choice, removes it, or moves it to another set.
- Passives: the attribute of an attribute passive and the jewel of a socket are chosen in a window over the tree (jewels with their image and mods, ✕ to stop tracking one), instead of the right click. These choices are kept with the character.
- Passives: a tree the game log does not cover from the start is declared in Edit mode, starting from the build's tree or from scratch; the log then follows the changes.
- Character export: a Skills section, each build gem marked ✓ or ✗.
- Manual estimate (setting "with the button"): the piece recommended by the build in a slot's detail is no longer estimated on opening, an "Estimate" button starts it. The waiting message wraps instead of overflowing.
- The flavour text of some uniques ("Countless…") and the jewel help line are no longer read as mods.
- Holding Alt also translates the what's new window.

## 0.6.3

- Estimate detail in full screen (button at the end of the listings read title, or to the right of the item when everything fits in one column; Esc to leave): the listings take as many columns as the width allows.
- The boundary between the calculation and the listings read can be dragged: the listings column widens over the calculation, which keeps its width and fades out underneath. Double click on the boundary: starting width.
- Listings read: a rating line too long wraps instead of widening its card.

## 0.6.2

- Passives: a jewel recommended by the build stays greyed out until something is socketed there. Hovering an allocated socket shows the jewel in it and the right click order to cycle.

## 0.6.1

- Passives: your tracked jewel shows in its socket with its real image, and its card on hover (mods included), whether or not the build recommends a jewel there.

## 0.6.0

- Passives: your actual tree, read from the game log, against the build's. Allocated in gold, to allocate in dashed gold, allocated outside the build in dark red; at the top, where you stand ("117 / 139 of the build") and a click to go to the passives to allocate or outside the build. A passive the build puts on a weapon set counts for that set.
- Stats computed as in game: base from level and class, life from Strength and mana from Intelligence, passive tree, quest rewards (resistances, spirit, life, Kaom's Lesson…) and increased percentages (life, mana, spirit, defences, attributes). Hovering a total shows each source and the calculation.
- Resistances shown as in game: effective, then the total before the cap in brackets.
- Jewels: Ctrl+Alt+C on a socketed jewel adds it to the tracked jewels, counted in the stats; Time-Lost jewels act on the passives allocated in their radius. In the tree, right click a socket to say which jewel is in it, and a badge on each jewel the build recommends: copied or forgotten.
- Export character (menu): gear, stats and their sources, passives and the gap with the build, jewels, Atlas, maps and quests, as you choose, in Markdown to paste into a conversation with an AI.
- Diagnosis: the image of a magic item whose suffix carries the name of another base ("of Convalescence") is the right one.

## 0.5.1

- Diagnosis: the image of some items no longer grows and shrinks in a loop (flickering display).

## 0.5.0

- Guide tab: the Mobalytics build author's texts (overview and the description of the step's variant), with headings, lists, links (YouTube in red, Twitch in purple) and game pills. Hovering a gem, an item or a passive shows its card. The texts are in English; update your build from the manager to get them.
- The step is only chosen in the top bar: the Stats, Skills, Passives and Guide tabs follow it. The league list moves between the character and the build.
- Market threshold in ex, chaos or div, in a single field (amount and currency); the settings lists take the full width.
- More complete French game texts: effects specific to each skill and gem descriptions, also on hover with Alt held.

## 0.4.0

- Interface language in the settings: French or English (the system language by default). Everything the app shows follows this choice; the game is still read in English (Ctrl+C, trade, poe.ninja).
- In French, game texts use the official translations read from the game files: item, unique, gem, rune and currency names, zones, classes and ascendancies, and mod lines (diagnosis, slot detail, listings, build recommendations, stats, waystones, passives). A line that is not recognised stays in English.
- Hold Alt in the app: everything switches to the other language while the key is held. The bottom bar shows this shortcut, apart from the game ones.
- French vocabulary aligned on the French version of the game.
- Levelling route, Atlas tree and what's new available in both languages; dates, percentages and decimal numbers written according to the language.

## 0.3.0

- Diagnosis rebuilt to answer "should I equip it?": the whole item (enlarged to fit the space), and at the top right the answer (better, worse, to check, build unique) with the score gap against your item. Two bands, "Compare to equipped" and "Compare to build", open the line-by-line comparison in large, over the whole window.
- Rings, charms and weapons compared at every slot: left / right, left / centre / right, set I / set II. One chip per slot in the bands, the best slot in the answer, each slot coloured by its answer.
- Uniques tab replaced by the slot detail: click an equipped item to see it against what the build recommends (✓ ~ ✗ line by line, match score, runes, recommended rarity read from Mobalytics, uniques with all their lines, price and trade search). The window grows with the available space.
- Item card on hovering a slot: the same layout (targeted mods in white, the others in grey, score). The star of an expected unique shows its card and price.
- Weapon lines as in game (damage coloured by element), with the DPS at the end of each damage line and the total (chaos included) after the attacks per second. Required level in red when it is above the character's. Flask and charm properties (life, mana, duration, charges), values changed by mods in blue.
- Inactive weapon set shown small at the edges of the grid, with its runes, as in game; switching sets swaps them with the large slots.
- Currency, runes, omens and other exchange market items: a detail screen instead of the diagnosis, with the price in large in ex, chaos and div, the price chart (7 days, 30 days or all), the traded volume and links to the trade site and poe.ninja. The same screen opens when clicking a line in the Market tab.
- Estimate detail: your whole item on the left; each listing with its weapon lines and DPS (gap against your weapon), its defences and its implicits in blue (gap against yours). Gaps written with a real minus sign. Re-estimate an item to see these details on its already read listings.
- Passives and Atlas in full screen, with a button to recentre (on the ascendancy for passives, without changing the zoom). The ascendancy sits at the centre of the tree with its artwork: the Ascendancies tab is gone. Jewels recommended by the build in their sockets (update your build to get them). Node tooltips with a fixed size whatever the zoom, round icons.
- Route: the quest rewards you picked are found in the game log and shown in green; those you can change have a short label at the end of the line and a small picker. Quest bonuses count (resistances, charm slot).
- Skills tab: the gem's weapon set as a badge at the end of the line.

## 0.2.9

- Mapping, at the bottom left once in endgame ("Route" button to go back to the levelling route): the current map with its timer, which counts the time spent in the map without hideout and AFK and pauses when back in town; deaths and town returns. Below, the session as a table: maps, play time, average time, maps per hour, deaths and returns.
- Maps tab on the right: key figures as cards, filters by tier and solo / group, deadliest waystone mods, history of all maps (waystone image of the tier, date, deaths, returns, duration; the detail and the waystone when hovering the line). A copied waystone (Ctrl+C) is linked to the next map opened.
- Solo or group: a map is a group map when you enter it without having used the device, or when another player enters or leaves it. In a group, the time shown is your own, not the whole group's.
- Atlas tab: the game's Atlas tree, browsable like the passive tree, with the allocated passives lit (from the game log) and their effects on hover.
- Bosses tab (experimental, to enable in the settings): the endgame bosses fought, with runs, deaths and average time.
- Route: what is already done is grouped by act.
- Durations in minutes and seconds.
- Interface: larger section titles and buttons, more readable mapping texts, fade at the bottom of the Market and Maps lists, Market search field at the height of the lists, top lists all the same colour, shorter activity header (class, level, zone).

## 0.2.8

- Settings: a settings page in the menu, saved with "Save". Game folder, trade estimate, estimate started on Ctrl+C (automatic by default) or with the button, detail or history opened on Ctrl+C, market threshold, automatic update check.
- Rare estimates rebuilt: each mod has a weight based on its market value, the item and each listing get a rating. The price comes from the trend of the 30 listings read, each weighing more the closer its rating is to the item's and the more recent it is. Confidence from the number of close and recent listings and the price spread; the range first when confidence is low. The least useful mods are dropped first.
- Estimate screen ("Details" button): price, search and criteria, source, and the listings read as cards (image, price, age, rating, share in the price, mods compared to yours). Re-estimate from the diagnosis or the detail, the previous estimate staying on screen until the new one.
- Diagnosis: "Estimate" card at the bottom, price at the top under the verdict, breadcrumb History › Diagnosis › Estimate. poe.ninja prices (uniques, currency) presented the same way, with a link to their poe.ninja page.
- Character tab: the bonuses of the worn gear added up, against what the build targets at the chosen step (implicits included), for the chosen weapon set. Resistances with the progression penalty and the 75% cap.
- Market tab on the right: poe.ninja prices by category, currency in its logical order, 7-day chart, search, league choice, refreshed every 15 minutes or on demand.
- History: "Estimate" button, price coloured by confidence, item type on the name line when there is room, alternating lines.
- Top bar: link to the build page, opened at the displayed step.
- Item card on hover: image of the item recommended by the build; unique star with image and market price.
- Ctrl+C brings back the Diagnosis tab, Ctrl+Alt+C the Equipment tab.

## 0.2.7

- Application icon, in the window, the taskbar and the applications menu (installed by the application itself on Linux).
- Update: a new version is checked every 5 minutes, the button appears without restarting.

## 0.2.6

- Skills tab: the weapon set to put each skill in (Set I, Set II or both), in the colour of the set in the Passives tab. Given by Mobalytics builds: update your build from the manager to get it.
- Diagnosis verdict (better, worse…) larger and more visible.

## 0.2.5

- Unique images: they were missing on a new install (the image index was built before the league was known, then kept for a week). It is now rebuilt as soon as the league is known, and by "Update catalogues".

## 0.2.4

- Builds added from the link of their page, on Mobalytics or Kami-labs: the steps, the recommended runes and the chosen quest rewards. Build manager to add them, update them from their page, reorder them, pick the followed one or delete them. Drag and drop of files is gone.
- Uniques recommended by the build: Uniques tab (price, trade search, variants using them), star on the slots concerned, badge in the diagnosis. An empty slot shows the recommended unique greyed out.
- Two weapon sets: Set I / Set II selector under the charms, shared with the Passives tab where each set's own passives are circled in its colour.
- Sockets and augments: socketed runes shown on items and recognised by name, empty sockets, runes recommended by the build, advice for empty sockets, lost runes flagged in the diagnosis.
- Two-column hover card: the item, and what the build recommends in that slot (base type, base defences, implicits, targeted lines marked ✓ ~ ✗, runes). The defences of armour pieces are compared as a total.
- Step selector: all the build steps, campaign included; another step than the current one is shown as a preview.
- Diagnosis in three parts: compared to your item, according to the build, then advice, price and confidence always visible at the bottom. Verdict at the top right, base defences and implicits of the item shown.
- The base counts: an item whose base does not suit the build (armour for an energy shield build, another weapon class, a staff of another element) is never recommended, and the reason comes first; a hybrid base is flagged. The implicits of the targeted base count, weapon damage is weighed by the build's damage type, and on a caster weapon spell levels and damage come first.
- Flasks: the amount recovered decides the verdict.
- More accurate price estimate: instant buyout listings only, outlier prices discarded, all the item's mods searched. If needed, the weakest are dropped but their slot is still required: an item with a weak mod is not worth the price of an item with an open slot. Mods are searched in a range around their value, and a caster weapon on the same base type. Without a recognised mod, the base price is estimated.
- More economical estimates: at most two searches per item, pace set on the limits announced by the server (other programs included), estimates kept 24 h from one session to the next.
- Prices shown in the most telling currency (divines, chaos or exalts), with the conversions in brackets, a range and a coloured confidence percentage.
- Advice, price and confidence shown with their label. An item "to sell to a vendor" that has a market price explains it: it is worth too little to be worth listing (10 ex threshold), and its price is in grey.
- History: item type, verdict as an icon before the name, price and confidence aligned right, fewer colours; on hover, a readable card with the verdict, the advice, the price in the three currencies and the confidence.
- Route: one line per step, details on hover (game texts in English), quest rewards chosen by the build, done steps ticked in green.
- Skills tab: description and effects of skills and supports on hover, type and level of the uncut gem, special gems (lineage) in colour, supports all horizontal or all vertical.
- "Vendor regex" button: copies a search made from the mods the build targets at the followed step; pasted into a vendor's search in game, it highlights the useful items.
- Cross to stop tracking an item, when hovering its slot.
- Menu redesigned: build manager, game folder, gear export (clipboard), catalogue update, what's new, clear history. This what's new window opens after an update.
- New look: tabs, cards for the route and the activity, top bar aligned on the frame with selectors sharing the width, consistent scrollbars, fades at the top and bottom of lists, shortcuts drawn as keyboard keys.
- Unique images in full resolution.
- Window: minimum size of 1200 × 1000.

## 0.2.3

- Faster item cards on hover, with an indicator while they open.

## 0.2.2

- Update: restarting after the install also works on Linux.

## 0.2.1

- MIT licence.

## 0.2.0

- First public version: diagnosis of copied items, tracked gear, levelling route, build guide and updates from GitHub.
