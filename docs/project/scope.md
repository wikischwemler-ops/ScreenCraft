# Project Scope

As of: 2026-11-30. Phase 1–2 (`target-analyzer`). Scope refined by the user on 2026-11-30. The priorities only set the order and are a proposal (OQ-03).

- Reference product: commercial Windows capture program, installed locally in version 2.2.13.0; current version according to the vendor is 2.4.0.0 (2026-11-03)
- Independent replacement name: ScreenCraft, chosen by the user on 2026-11-30; trademark and name check pending (OQ-04). Name, logo, icons, texts and assets of the reference product are not reused.
- Target OS: Windows 11. Other platforms are not required. Processor architecture open (OQ-08).
- Authorized reference materials: visible user interface, official documentation, observation permitted by the user
- Test accounts/data ownership: only the project's own test data; cloud accounts not yet decided (OQ-06)
- Intended users: see below

## Type of access

Mixed: official documentation plus the visible user interface (clean room). The user approved observation on 2026-11-04 (OQ-01). A first attempt was stopped at the user's request. Its findings have not yet been recorded as evidence, so the inventory is still based on the documentation.

In the installation folder, only the file list and the version information of the executable were read. The file list does not feed into requirements. Decompiling, disassembling, unpacking and bypassing license checks are excluded.

## User groups and main workflows

| Group | Goal |
|---|---|
| Individual office users | Capture a screen region, mark it up, paste it |
| Technical writing and training | Assemble image sequences into guides |
| Support and development | Report bugs with images so they can be reproduced |
| Administration (later) | Set features centrally, if OQ-18 allows it |

Main workflows:

1. Capture by key press; the file automatically lands in the capture folder and on the clipboard.
2. Open a capture in the editor, annotate it, save and copy it.
3. Combine several captures into one document.
4. Save a capture locally, pass it on by drag and drop, or send it to a destination.

## In scope

User requirement (2026-11-30): all features of the reference product except social media integrations, video features, the settings dialog and the Quick Capture menu, rebuilt by legal means. All entries in [feature-inventory.md](feature-inventory.md) without priority X are in scope. The priorities only set the order.

Proposal for the first pass (P0, approval pending: OQ-03):

- [ ] Always available in the notification area (tray), with global keyboard shortcuts / fast capture / P0 / H§6.1, H§6.5
- [ ] Capture of region, window, full screen and last region / exact image without rework / P0 / H§7.1–7.3, F
- [ ] Automatic capture folder and clipboard / no file name needed / P0 / H§6.2, H§7.5
- [ ] Main window with capture history, filter, file actions and drag and drop / find and pass on captures / P0 / H§10, H§11
- [ ] Vector editor with the core tools / explain captures and hide data / P0 / H§12, F
- [ ] Image export PNG and JPEG / reuse the result / P0 / H§6.4, H§11.1
- [ ] Own, openly documented project format for editable images / change annotations later / P0, deliberate product decision

Then P1: scrolling capture, multiple capture folders, document generator, OCR, QR code, color picker, email and file transfer.
Then P2: Android image capture, cloud storage, AI features, command line, multiple languages.

How basic values such as keyboard shortcuts and the save folder are set without a settings dialog is open (OQ-18).

## Out of scope

- All social media integrations and sharing, for example Facebook and Instagram. Classification of Imgur: OQ-05.
- ~~All video features~~ – lifted on 2026-12-12: the user asked for the video features to be rebuilt, see [video-requirements.md](video-requirements.md). Still excluded: videos from Android devices and YouTube.
- The settings dialog of the reference product, including settings export. Whether administrator policies fall under this is clarified by OQ-18.
- The Quick Capture menu. Which user interface element exactly is meant is clarified by OQ-19.
- Name, logo, icons, stamps, manual and user interface texts of the reference product
- Vendor services (the vendor's cloud service, license activation, automatic updates, usage statistics sent to the vendor)
- Unlock logic such as FREE/PRO, branding in exports
- Reading or writing the reference product's own file format; its internals are not documented (OQ-07)
- Reusing the names of command-line options, settings keys and registry values; own naming instead
- Platforms other than Windows 11

## Constraints

- Rules from [implementation-rules.md](../implementation-rules.md), especially 15–23.
- Only described functionality is rebuilt, not text or design. Sources are reproduced in these documents only in our own words.
- According to license section V, the manual must not be copied. It does not go into the repository.
- `cargo` and `rustc` are missing. Installing them is only needed for implementation and remains the user's decision.
- Libraries are only chosen and checked for licenses in phase 5. The vendor's list is not a requirement for this.

## Risks and open questions

| ID | Risk | Impact | Handling |
|---|---|---|---|
| R-01 | License section IV.A forbids, without written permission, any attempt to reconstruct or discover source code or "underlying algorithms". Whether pure observation falls under this is unclear. | On violation, the license ends immediately (VI); French law applies, place of jurisdiction is Toulouse. | OQ-01: observation approved by the user, not legally reviewed |
| R-02 | User interface and workflows may be relevant under copyright or trademark law if they are too close to the original. | Legal risk on publication | own design, OQ-02 |
| R-03 | The installed version is older than the current one, and the manual partly describes older states. | Wrong requirements | OQ-09, sources given per feature |
| R-04 | PRO features cannot be observed without a PRO license. | Documented state only, lower certainty | OQ-10 |
| R-05 | Scrolling capture, automatic blurring and Windows capture with HDR are technically demanding. | Delay | P1/P2, check in phase 5 |
| R-06 | 143 sharing destinations are mentioned but not publicly listed. | Inventory incomplete | OQ-11 |
| R-07 | Without a settings dialog, there is no way to adjust basic values. | Keyboard shortcut conflicts, unsuitable save location | OQ-18, OQ-14 |

The full list of open questions is in [open-questions.md](open-questions.md).
