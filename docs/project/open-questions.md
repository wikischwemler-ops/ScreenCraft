# Open Questions

As of: 2026-11-30. Unknowns stay open here and are not turned into requirements.

## To decide before phase 3

### OQ-01: Is observing the program covered by the license? (decided)

- **Evidence:** License section IV.A forbids, without the vendor's written permission, disassembling and decompiling, and also any attempt "in any manner" to reconstruct or discover source code or "underlying algorithms". The text contains no explicit ban on building a similar product or on observing the program. License section VI ends the license immediately on a violation and requires the software to be destroyed. French law applies (X), place of jurisdiction is Toulouse (XI).
- **Unclear:** Whether normal use and documentation of the visible behavior with the goal of a rebuild falls under this.
- **Note, not legal advice:** As I understand it, EU Software Directive 2009/24/EC Art. 5(3) and Art. 8 allow lawful users to observe and test the functioning of a program within permitted use, and contract clauses to the contrary are void. This has not been checked for this case.
- **User decision (2026-11-04):** Observation approved. The legal question itself remains unreviewed. Only operating the program and documenting its visible behavior is allowed, without interfering with the program.

### OQ-02: Will the rebuild be published or only used privately?

- **Why it matters:** Legal risk, choice of license, codec questions and the depth of phase 9 depend on it. If published, a legal review under rule 23 is advisable.

### OQ-03: Is the P0 scope approved as the first pass?

- **Proposal:** Image capture, main window, core editor tools, PNG and JPEG. OCR and scrolling capture follow in later passes.
- **Requirement (2026-11-30):** All features except social media, video, settings dialog and Quick Capture menu. This fixes the overall goal, but not yet the order.

### OQ-04: What should the rebuild be called?

- **Condition:** The name must be clearly independent. A trademark check is still pending before publication.
- **User decision (2026-11-30):** ScreenCraft.
- **Open:** Trademark and name check before publication, for example at DPMA and EUIPO and by web search. Not checked so far.

### OQ-05: Does Imgur count as social media?

- **Status:** Provisionally excluded. YouTube is already ruled out by the video exclusion. Imgur is listed in the vendor's information as a sharing destination for images and has community features.

### OQ-06: Which accounts and test data are available?

- **Why it matters:** S-02 to S-05 need our own test accounts. Observation may only take place with non-sensitive test content, not with private files.

## Functional questions

### OQ-07: Should files in the reference product's own format be readable?

- **Status:** Excluded. The format is not documented, and license section IV.A might also cover analyzing it. Anyone who wants to keep old captures uses the exported images.

### OQ-08: Only x64 or also ARM64?

- **Status:** The reference product supports both (H§3). Proposal: x64 first, because the test machine is AMD64 according to `PROCESSOR_ARCHITECTURE`.

### OQ-09: Which version is the reference?

- **Evidence:** 2.2.13.0 is installed, 2.4.0.0 is current. The manual says 2026 but partly describes older behavior: recording via AVI (MP4 since 2.3.8.0), scrolling capture (replaced in 2.4.0.0), subtitles (changed in 2.3.8.0).
- **Proposal:** The observable reference stays the installed version, so no update is needed. Newer features count as documented, not observed.

### OQ-10: Is the local installation FREE or PRO?

- **Why it matters:** Without a license, PRO features can only be described from the documentation. The lock is not bypassed.

### OQ-11: Which of the 143 sharing destinations exist?

- **Status:** The features page names 143 services, but only about a dozen are publicly named. The list can only be checked on the program's settings page (after OQ-01). If social media destinations show up there, they remain excluded.

### OQ-12: Is operation without installation needed?

- **Contradiction:** The features page offers it. Release 2.3.0.0 says portable mode is dropped. Release 2.4.0.0 again lists standalone EXE, ZIP and MSI packages.

### OQ-13: How do we handle online AI and translation?

- **Status:** C-12 and E-25 send images or text to third-party services. Proposal: only after explicit consent in the program and only from P2 on; provider still open.

### OQ-14: Adopt the default key assignment?

- **Status:** Whether the `PrintScreen` key becomes the default as in the reference product is decided in phase 4. Otherwise both programs could compete for the same key at the same time. Whether shortcuts can be changed depends on OQ-18.

### OQ-18: How are basic values set without a settings dialog?

- **Background:** The settings dialog of the reference product is excluded (X-09). The rebuild still needs some basic values: keyboard shortcuts (B-02), save folder and file name (B-05), automatic cleanup (W-06), mouse pointer in the capture (C-05).
- **Options:**
  1. Fixed default values, not changeable.
  2. Our own minimal configuration, for example a text file or a very small dialog of our own, not modeled on the reference product.
  3. Not configurable at all, and features that only work through settings are dropped.
- **Also to clarify:** Whether administrator policies (B-10) fall under the settings exclusion.
- **Decision:** open, the user will be asked.

### OQ-19: What exactly is the Quick Capture menu?

- **Status:** The term does not appear in the evaluated sources. Possible meanings: the context menu in the notification area (tray) (B-01), the drop-down list next to the capture button in the main window, or a quick menu that newer versions show after a capture.
- **Provisionally:** Only a dedicated menu for quickly choosing the capture type is excluded. Capture by keyboard shortcut (C-01 to C-04) stays in scope. The notification area (tray) icon (B-01) stays until the user decides otherwise.

## Lower priority

- **OQ-15:** Windows specifics (windows with elevated privileges, display scaling, multiple monitors) are barely documented and need observation or our own tests.
- **OQ-16:** The vendor's FREE/PRO comparison page was not found. PRO information comes from the pricing page and the manual.
- **OQ-17:** The normal settings interface and the menus are only partly documented. The manual's illustrations were not evaluated.

## Decisions of 2026-11-30

On 2026-11-30 the user asked to keep working through to the finished release without further questions. The following points were therefore decided within the scope of this instruction. They can be changed in later versions.

| Question | Decision | Reason |
|---|---|---|
| OQ-02 | Public since 2026-12-11 at the user's request (MIT license). The reference product is not named anywhere in the repository. | – |
| OQ-03 | Version 0.1.0 includes P0 and selected P1 features, see [specification.md](specification.md). Everything else follows in later versions. | Deliverable in one pass |
| OQ-05 | Imgur stays excluded. | Platform with community features, close to social media |
| OQ-06 | No cloud destinations in 0.1.0, so no test accounts needed. | — |
| OQ-08 | x64 only. | Test machine is x64 |
| OQ-09 | The reference is the installed version 2.2.13.0 plus documentation. | No update needed |
| OQ-12 | Delivered as a single EXE in a ZIP, without installation. | Simplest distribution |
| OQ-13 | No online AI and no translation in 0.1.0. | Data protection, no provider chosen |
| OQ-14 | Own default shortcuts with Ctrl+Alt instead of the PrintScreen key, so ScreenCraft can run alongside the reference product. | No conflict |
| OQ-18 | Own minimal configuration as a text file `%APPDATA%\ScreenCraft\config.toml`, without a dialog. If it is missing, default values apply, and ScreenCraft creates it with comments. Administrator policies are dropped. | The settings dialog is excluded, but basic values stay adjustable |
| OQ-19 | The menu in the notification area (tray) contains only "Open main window" and "Exit", no capture types. Captures are started via keyboard shortcuts and the buttons in the main window. | The Quick Capture menu is excluded |
