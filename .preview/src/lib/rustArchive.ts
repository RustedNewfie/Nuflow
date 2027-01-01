import JSZip from 'jszip';
import cargoTomlRaw from '../../../Cargo.toml?raw';
import buildRsRaw from '../../../build.rs?raw';
import libRsRaw from '../../../src/lib.rs?raw';
import mainRsRaw from '../../../src/main.rs?raw';
import cliRsRaw from '../../../src/cli.rs?raw';
import appModRsRaw from '../../../src/app/mod.rs?raw';
import appConsoleRsRaw from '../../../src/app/console.rs?raw';
import appThemeRsRaw from '../../../src/app/theme.rs?raw';
import appFlagsRsRaw from '../../../src/app/flags.rs?raw';
import appDialogsRsRaw from '../../../src/app/dialogs.rs?raw';
import appOptionsRsRaw from '../../../src/app/options.rs?raw';
import appQueueRsRaw from '../../../src/app/queue.rs?raw';
import appWorkerRsRaw from '../../../src/app/worker.rs?raw';
import typesRsRaw from '../../../src/types.rs?raw';
import errorsRsRaw from '../../../src/errors.rs?raw';
import menuRsRaw from '../../../src/menu.rs?raw';
import macosOpenRsRaw from '../../../src/macos_open.rs?raw';
import imagingRsRaw from '../../../src/imaging.rs?raw';
import htmlCleanupRsRaw from '../../../src/html_cleanup.rs?raw';
import cssCleanupRsRaw from '../../../src/css_cleanup.rs?raw';
import cssCleanupFontsRsRaw from '../../../src/css_cleanup/fonts.rs?raw';
import cssCleanupLayoutRsRaw from '../../../src/css_cleanup/layout.rs?raw';
import cssCleanupScannerRsRaw from '../../../src/css_cleanup/scanner.rs?raw';
import cssCleanupSharedRsRaw from '../../../src/css_cleanup/shared.rs?raw';
import cssCleanupUnusedRsRaw from '../../../src/css_cleanup/unused.rs?raw';
import resourcesRsRaw from '../../../src/resources.rs?raw';
import pipelineModRsRaw from '../../../src/pipeline/mod.rs?raw';
import pipelineValidatorRsRaw from '../../../src/pipeline/validator.rs?raw';
import i18nModRsRaw from '../../../src/i18n/mod.rs?raw';
import i18nExtraRsRaw from '../../../src/i18n/extra.rs?raw';
import appTestsRsRaw from '../../../tests/app_tests.rs?raw';
import cliTestsRsRaw from '../../../tests/cli_tests.rs?raw';
import commonModTestsRsRaw from '../../../tests/common/mod.rs?raw';
import corpusTestsRsRaw from '../../../tests/corpus_tests.rs?raw';
import cssCleanupTestsRsRaw from '../../../tests/css_cleanup_tests.rs?raw';
import htmlCleanupTestsRsRaw from '../../../tests/html_cleanup_tests.rs?raw';
import i18nTestsRsRaw from '../../../tests/i18n_tests.rs?raw';
import imagingTestsRsRaw from '../../../tests/imaging_tests.rs?raw';
import pipelineProcessTestsRsRaw from '../../../tests/pipeline_process_tests.rs?raw';
import pipelineValidatorTestsRsRaw from '../../../tests/pipeline_validator_tests.rs?raw';
import propertyTestsRsRaw from '../../../tests/property_tests.rs?raw';
import resourcesTestsRsRaw from '../../../tests/resources_tests.rs?raw';
import typesTestsRsRaw from '../../../tests/types_tests.rs?raw';
import epubcheckExportRsRaw from '../../../examples/epubcheck_export.rs?raw';
import localesGeneratedRaw from './locales.generated.json?raw';
import i18nEnRsRaw from '../../../src/i18n/en.rs?raw';
import i18nEsRsRaw from '../../../src/i18n/es.rs?raw';
import i18nFrRsRaw from '../../../src/i18n/fr.rs?raw';
import i18nPtRsRaw from '../../../src/i18n/pt.rs?raw';
import i18nDeRsRaw from '../../../src/i18n/de.rs?raw';
import i18nTrRsRaw from '../../../src/i18n/tr.rs?raw';
import i18nPlRsRaw from '../../../src/i18n/pl.rs?raw';
import i18nCsRsRaw from '../../../src/i18n/cs.rs?raw';
import i18nSvRsRaw from '../../../src/i18n/sv.rs?raw';
import i18nFiRsRaw from '../../../src/i18n/fi.rs?raw';
import i18nNbRsRaw from '../../../src/i18n/nb.rs?raw';
import i18nDaRsRaw from '../../../src/i18n/da.rs?raw';
import i18nSkRsRaw from '../../../src/i18n/sk.rs?raw';
import i18nSlRsRaw from '../../../src/i18n/sl.rs?raw';
import i18nHrRsRaw from '../../../src/i18n/hr.rs?raw';
import i18nItRsRaw from '../../../src/i18n/it.rs?raw';
import i18nNlRsRaw from '../../../src/i18n/nl.rs?raw';
import i18nHuRsRaw from '../../../src/i18n/hu.rs?raw';
import i18nRoRsRaw from '../../../src/i18n/ro.rs?raw';
import i18nLtRsRaw from '../../../src/i18n/lt.rs?raw';
import i18nLvRsRaw from '../../../src/i18n/lv.rs?raw';
import i18nEtRsRaw from '../../../src/i18n/et.rs?raw';
import i18nIsRsRaw from '../../../src/i18n/is.rs?raw';
import i18nCaRsRaw from '../../../src/i18n/ca.rs?raw';
import i18nEuRsRaw from '../../../src/i18n/eu.rs?raw';
import i18nGlRsRaw from '../../../src/i18n/gl.rs?raw';
import i18nCyRsRaw from '../../../src/i18n/cy.rs?raw';
import i18nGaRsRaw from '../../../src/i18n/ga.rs?raw';
import i18nMtRsRaw from '../../../src/i18n/mt.rs?raw';
import i18nSqRsRaw from '../../../src/i18n/sq.rs?raw';
import i18nViRsRaw from '../../../src/i18n/vi.rs?raw';
import i18nIdRsRaw from '../../../src/i18n/id.rs?raw';
import i18nMsRsRaw from '../../../src/i18n/ms.rs?raw';
import i18nFilRsRaw from '../../../src/i18n/fil.rs?raw';
import i18nSwRsRaw from '../../../src/i18n/sw.rs?raw';
import i18nUkRsRaw from '../../../src/i18n/uk.rs?raw';
import i18nBgRsRaw from '../../../src/i18n/bg.rs?raw';
import i18nSrRsRaw from '../../../src/i18n/sr.rs?raw';
import i18nRuRsRaw from '../../../src/i18n/ru.rs?raw';
import i18nBeRsRaw from '../../../src/i18n/be.rs?raw';
import i18nMkRsRaw from '../../../src/i18n/mk.rs?raw';
import i18nElRsRaw from '../../../src/i18n/el.rs?raw';
import i18nHyRsRaw from '../../../src/i18n/hy.rs?raw';
import i18nKaRsRaw from '../../../src/i18n/ka.rs?raw';
import readmeMdRaw from '../../../README.md?raw';
import userGuideMdRaw from '../../../USER_GUIDE.md?raw';
import changelogMdRaw from '../../../CHANGELOG.md?raw';
import licenseRaw from '../../../LICENSE?raw';
import skillMdRaw from '../../../SKILL.md?raw';
import fontLicenseRaw from '../../../assets/FONT-LICENSE.txt?raw';
import lucideLicenseRaw from '../../../assets/LUCIDE-LICENSE.txt?raw';
import bitterProRegularUrl from '../../../assets/BitterPro-Regular.ttf?url';
import bitterProBoldUrl from '../../../assets/BitterPro-Bold.ttf?url';
import dejaVuSansUrl from '../../../assets/DejaVuSans.ttf?url';
import iconBookUrl from '../../../assets/icons/book.png?url';
import iconSettingsUrl from '../../../assets/icons/settings.png?url';
import iconAboutUrl from '../../../assets/icons/about.png?url';
import iconAddFilesUrl from '../../../assets/icons/add_files.png?url';
import iconClearUrl from '../../../assets/icons/clear.png?url';
import iconImageResizerUrl from '../../../assets/icons/image_resizer.png?url';
import iconLayoutUrl from '../../../assets/icons/layout.png?url';
import iconFolderUrl from '../../../assets/icons/folder.png?url';
import iconPreviewUrl from '../../../assets/icons/preview.png?url';
import iconCompressUrl from '../../../assets/icons/compress.png?url';
import iconTranslateUrl from '../../../assets/icons/translate.png?url';
import iconSlidersUrl from '../../../assets/icons/sliders.png?url';
import iconSparklesUrl from '../../../assets/icons/sparkles.png?url';
import iconPngUrl from '../../../assets/icon.png?url';
import iconIcoUrl from '../../../assets/icon.ico?url';
import dmgBackgroundUrl from '../../../assets/dmg_background.png?url';
import buildUniversalShRaw from '../../../scripts/build-universal.sh?raw';
import buildWindowsPs1Raw from '../../../scripts/build-windows.ps1?raw';
import buildLinuxShRaw from '../../../scripts/build-linux.sh?raw';
import nuflowIssRaw from '../../../installer/windows/nuflow.iss?raw';
import nuflowDesktopRaw from '../../../installer/linux/io.github.rustednewfie.nuflow-epub-optimizer.desktop?raw';
import checkVersionSyncShRaw from '../../../scripts/check-version-sync.sh?raw';
import generateCorpusPyRaw from '../../../scripts/generate-corpus.py?raw';
import generatePreviewLocalesPyRaw from '../../../scripts/generate-preview-locales.py?raw';
import ciWorkflowYmlRaw from '../../../.github/workflows/ci.yml?raw';
import releaseWorkflowYmlRaw from '../../../.github/workflows/release.yml?raw';
import nightlyMacosYmlRaw from '../../../.github/workflows/nightly-macos.yml?raw';
import dependabotAutoMergeYmlRaw from '../../../.github/workflows/dependabot-auto-merge.yml?raw';
import packageJsonRaw from '../../../package.json?raw';
import cargoLockRaw from '../../../Cargo.lock?raw';
import packageLockJsonRaw from '../../../package-lock.json?raw';
import fuzzCargoTomlRaw from '../../../fuzz/Cargo.toml?raw';
import fuzzCssCleanupRsRaw from '../../../fuzz/fuzz_targets/css_cleanup.rs?raw';
import fuzzHtmlCleanupRsRaw from '../../../fuzz/fuzz_targets/html_cleanup.rs?raw';
import fuzzImagingDetectRsRaw from '../../../fuzz/fuzz_targets/imaging_detect.rs?raw';
import fuzzOpfValidateRsRaw from '../../../fuzz/fuzz_targets/opf_validate.rs?raw';
import fuzzZipEntriesRsRaw from '../../../fuzz/fuzz_targets/zip_entries.rs?raw';
import corpusMdRaw from '../../../tests/corpus/CORPUS.md?raw';
import licenseCorpusMdRaw from '../../../tests/corpus/LICENSE-CORPUS.md?raw';

const corpusEpubGlob = import.meta.glob<string>('../../../tests/corpus/*/*.epub', {
  query: '?url',
  import: 'default',
  eager: true,
});

export interface RustFileEntry {
  path: string;
  group: 'Manifest & Docs' | 'Rust Modules' | 'Standalone Tests';
  content: string;
  summary: string;
}

// NF-08: preview locale snapshot generated from src/i18n/*.rs by
// scripts/generate-preview-locales.py (CI drift-checks it); the Rust sources
// remain the single source of truth, no hand-maintained TS locale copy.
export const PREVIEW_LOCALES: {
  languages: string[];
  locales: Record<string, Record<string, string>>;
  extra?: Record<string, Record<string, string>>;
} = JSON.parse(localesGeneratedRaw);

export const RUST_FILES: RustFileEntry[] = [
  {
    path: 'Cargo.toml',
    group: 'Manifest & Docs',
    content: cargoTomlRaw,
    summary: 'Nuflow - EPUB Optimizer v0.13.0 manifest ([lib] + [[bin]]), MIT license, bundle metadata, and muda.',
  },
  {
    path: 'build.rs',
    group: 'Manifest & Docs',
    content: buildRsRaw,
    summary: 'Windows-only build script embedding assets/icon.ico and VERSIONINFO metadata via rc.exe or windres (zero build-dependencies).',
  },
  {
    path: 'src/lib.rs',
    group: 'Rust Modules',
    content: libRsRaw,
    summary: 'Library crate root exporting all modules for both the binary entrypoint and standalone tests/.',
  },
  {
    path: 'src/main.rs',
    group: 'Rust Modules',
    content: mainRsRaw,
    summary: 'Thin binary launcher (Windows GUI subsystem in release) delegating to nuflow_epub_optimizer::app::run().',
  },
  {
    path: 'src/cli.rs',
    group: 'Rust Modules',
    content: cliRsRaw,
    summary: 'Headless CLI (NF2-01): optimize/--help/--version without the GUI; gui feature gates eframe/egui.',
  },
  {
    path: 'src/app/mod.rs',
    group: 'Rust Modules',
    content: appModRsRaw,
    summary: 'egui GUI shell (v0.13.0): Bitter Pro typography, Lucide icons, high-contrast E-Ink layout, queue, Settings/About wiring, and eframe entry point.',
  },
  {
    path: 'src/app/console.rs',
    group: 'Rust Modules',
    content: appConsoleRsRaw,
    summary: 'Compact filename-only console log formatting, localized net-savings/growth summaries, color palette, and selectable LayoutJob builder.',
  },
  {
    path: 'src/app/theme.rs',
    group: 'Rust Modules',
    content: appThemeRsRaw,
    summary: 'Dual E-Ink Light/Dark visuals, bundled Lucide icon textures, button helpers, card frame, and default 512x512 app icon loader.',
  },
  {
    path: 'src/app/flags.rs',
    group: 'Rust Modules',
    content: appFlagsRsRaw,
    summary: 'Painted 18x12 country/region flag renderer covering all 44 supported UI languages.',
  },
  {
    path: 'src/app/dialogs.rs',
    group: 'Rust Modules',
    content: appDialogsRsRaw,
    summary: 'Localized Settings & About dialogs, red heart LayoutJob (ABOUT_HEART_COLOR), deferred Save/Reset apply, and theme-aware validation messages.',
  },
  {
    path: 'src/app/options.rs',
    group: 'Rust Modules',
    content: appOptionsRsRaw,
    summary: 'Balanced 2-column Standard Optimizations and Experimental Features option cards.',
  },
  {
    path: 'src/app/queue.rs',
    group: 'Rust Modules',
    content: appQueueRsRaw,
    summary: 'Framed drag-and-drop EPUB queue card with numbered rows, per-row remove buttons, and solid scrollbar.',
  },
  {
    path: 'src/app/worker.rs',
    group: 'Rust Modules',
    content: appWorkerRsRaw,
    summary: 'Unified background batch worker for Preview (dry run) and Convert modes with consistent metadata byte tracking.',
  },
  {
    path: 'src/types.rs',
    group: 'Rust Modules',
    content: typesRsRaw,
    summary: 'AppTheme, OutputFormat, Settings, Stats, dimension bounds, and settings.cfg persistence.',
  },
  {
    path: 'src/errors.rs',
    group: 'Rust Modules',
    content: errorsRsRaw,
    summary: 'Typed error codes for localized pipeline error headlines (NF-10).',
  },
  {
    path: 'src/menu.rs',
    group: 'Rust Modules',
    content: menuRsRaw,
    summary: 'Localized macOS native application menu (About/Settings/Hide/Quit Nuflow - EPUB Optimizer, Edit, Window).',
  },
  {
    path: 'src/macos_open.rs',
    group: 'Rust Modules',
    content: macosOpenRsRaw,
    summary: 'macOS Finder "Open With" handler: kAEOpenDocuments Apple Event queues EPUB paths into the batch queue.',
  },
  {
    path: 'src/imaging.rs',
    group: 'Rust Modules',
    content: imagingRsRaw,
    summary: 'WebP/JPEG/PNG encoding, alpha-over-white JPEG compositing, resizing, and 4-level grayscale.',
  },
  {
    path: 'src/html_cleanup.rs',
    group: 'Rust Modules',
    content: htmlCleanupRsRaw,
    summary: 'Standard automatic <img> alt cleanup plus experimental HTML/OCR text-node cleanup.',
  },
  {
    path: 'src/css_cleanup.rs',
    group: 'Rust Modules',
    content: cssCleanupRsRaw,
    summary: 'Facade re-exporting font removal, reflow layout stripping, unused CSS pruning, and shared CSS comment stripper.',
  },
  {
    path: 'src/css_cleanup/fonts.rs',
    group: 'Rust Modules',
    content: cssCleanupFontsRsRaw,
    summary: 'Remove embedded font files, OPF items, font-only encryption entries, and @font-face / font-family references.',
  },
  {
    path: 'src/css_cleanup/layout.rs',
    group: 'Rust Modules',
    content: cssCleanupLayoutRsRaw,
    summary: 'Drop fixed/absolute/sticky/flex/grid CSS rules, fixed viewport metas, and pre-paginated rendition metadata.',
  },
  {
    path: 'src/css_cleanup/scanner.rs',
    group: 'Rust Modules',
    content: cssCleanupScannerRsRaw,
    summary: 'Shared UTF-8-safe CSS scanner (comment/string skipping, brace matching, selector splitting, identifier checks).',
  },
  {
    path: 'src/css_cleanup/shared.rs',
    group: 'Rust Modules',
    content: cssCleanupSharedRsRaw,
    summary: 'Shared CSS/markup file predicates, style block regex, and inline style attribute rewrite helper.',
  },
  {
    path: 'src/css_cleanup/unused.rs',
    group: 'Rust Modules',
    content: cssCleanupUnusedRsRaw,
    summary: 'Opt-in fail-closed unused stylesheet & selector rule cleanup across CSS and HTML/SVG <style> blocks.',
  },
  {
    path: 'src/resources.rs',
    group: 'Rust Modules',
    content: resourcesRsRaw,
    summary: 'Case-insensitive OPF detection, comment-safe URI rewriting, OS junk scrubbing, cover protection, and OPF manifest reconciliation.',
  },
  {
    path: 'src/pipeline/mod.rs',
    group: 'Rust Modules',
    content: pipelineModRsRaw,
    summary: 'EPUB ZIP processing pipeline (fail-fast output check, shared ZIP safety guard, OS junk scrub, cleanup, validation & atomic save).',
  },
  {
    path: 'src/pipeline/validator.rs',
    group: 'Rust Modules',
    content: pipelineValidatorRsRaw,
    summary: 'Sigil-inspired single-pass EPUB validator (ZIP/mimetype, UTF-8, XML/XHTML well-formedness, OPF/spine/toc/cover/guide & internal links).',
  },
  {
    path: 'src/i18n/mod.rs',
    group: 'Rust Modules',
    content: i18nModRsRaw,
    summary: '44-language registry, macOS/Windows/POSIX system locale detector, and 97-field Translations schema with tooltips.',
  },
  {
    path: 'src/i18n/extra.rs',
    group: 'Rust Modules',
    content: i18nExtraRsRaw,
    summary: 'Exhaustive 44-language UI helper strings (theme labels, headings, short labels, OS junk/unused CSS labels & tooltips, batch savings/growth summaries).',
  },
  { path: 'src/i18n/en.rs', group: 'Rust Modules', content: i18nEnRsRaw, summary: 'English localization strings.' },
  { path: 'src/i18n/es.rs', group: 'Rust Modules', content: i18nEsRsRaw, summary: 'Español localization strings.' },
  { path: 'src/i18n/fr.rs', group: 'Rust Modules', content: i18nFrRsRaw, summary: 'Français localization strings.' },
  { path: 'src/i18n/pt.rs', group: 'Rust Modules', content: i18nPtRsRaw, summary: 'Português localization strings.' },
  { path: 'src/i18n/de.rs', group: 'Rust Modules', content: i18nDeRsRaw, summary: 'Deutsch localization strings.' },
  { path: 'src/i18n/tr.rs', group: 'Rust Modules', content: i18nTrRsRaw, summary: 'Türkçe localization strings.' },
  { path: 'src/i18n/pl.rs', group: 'Rust Modules', content: i18nPlRsRaw, summary: 'Polski localization strings.' },
  { path: 'src/i18n/cs.rs', group: 'Rust Modules', content: i18nCsRsRaw, summary: 'Čeština localization strings.' },
  { path: 'src/i18n/sv.rs', group: 'Rust Modules', content: i18nSvRsRaw, summary: 'Svenska localization strings.' },
  { path: 'src/i18n/fi.rs', group: 'Rust Modules', content: i18nFiRsRaw, summary: 'Suomi localization strings.' },
  { path: 'src/i18n/nb.rs', group: 'Rust Modules', content: i18nNbRsRaw, summary: 'Norsk localization strings.' },
  { path: 'src/i18n/da.rs', group: 'Rust Modules', content: i18nDaRsRaw, summary: 'Dansk localization strings.' },
  { path: 'src/i18n/sk.rs', group: 'Rust Modules', content: i18nSkRsRaw, summary: 'Slovenčina localization strings.' },
  { path: 'src/i18n/sl.rs', group: 'Rust Modules', content: i18nSlRsRaw, summary: 'Slovenščina localization strings.' },
  { path: 'src/i18n/hr.rs', group: 'Rust Modules', content: i18nHrRsRaw, summary: 'Hrvatski localization strings.' },
  { path: 'src/i18n/it.rs', group: 'Rust Modules', content: i18nItRsRaw, summary: 'Italiano localization strings.' },
  { path: 'src/i18n/nl.rs', group: 'Rust Modules', content: i18nNlRsRaw, summary: 'Nederlands localization strings.' },
  { path: 'src/i18n/hu.rs', group: 'Rust Modules', content: i18nHuRsRaw, summary: 'Magyar localization strings.' },
  { path: 'src/i18n/ro.rs', group: 'Rust Modules', content: i18nRoRsRaw, summary: 'Română localization strings.' },
  { path: 'src/i18n/lt.rs', group: 'Rust Modules', content: i18nLtRsRaw, summary: 'Lietuvių localization strings.' },
  { path: 'src/i18n/lv.rs', group: 'Rust Modules', content: i18nLvRsRaw, summary: 'Latviešu localization strings.' },
  { path: 'src/i18n/et.rs', group: 'Rust Modules', content: i18nEtRsRaw, summary: 'Eesti localization strings.' },
  { path: 'src/i18n/is.rs', group: 'Rust Modules', content: i18nIsRsRaw, summary: 'Íslenska localization strings.' },
  { path: 'src/i18n/ca.rs', group: 'Rust Modules', content: i18nCaRsRaw, summary: 'Català localization strings.' },
  { path: 'src/i18n/eu.rs', group: 'Rust Modules', content: i18nEuRsRaw, summary: 'Euskara localization strings.' },
  { path: 'src/i18n/gl.rs', group: 'Rust Modules', content: i18nGlRsRaw, summary: 'Galego localization strings.' },
  { path: 'src/i18n/cy.rs', group: 'Rust Modules', content: i18nCyRsRaw, summary: 'Cymraeg localization strings.' },
  { path: 'src/i18n/ga.rs', group: 'Rust Modules', content: i18nGaRsRaw, summary: 'Gaeilge localization strings.' },
  { path: 'src/i18n/mt.rs', group: 'Rust Modules', content: i18nMtRsRaw, summary: 'Malti localization strings.' },
  { path: 'src/i18n/sq.rs', group: 'Rust Modules', content: i18nSqRsRaw, summary: 'Shqip localization strings.' },
  { path: 'src/i18n/vi.rs', group: 'Rust Modules', content: i18nViRsRaw, summary: 'Tiếng Việt localization strings.' },
  { path: 'src/i18n/id.rs', group: 'Rust Modules', content: i18nIdRsRaw, summary: 'Bahasa Indonesia localization strings.' },
  { path: 'src/i18n/ms.rs', group: 'Rust Modules', content: i18nMsRsRaw, summary: 'Bahasa Melayu localization strings.' },
  { path: 'src/i18n/fil.rs', group: 'Rust Modules', content: i18nFilRsRaw, summary: 'Filipino / Tagalog localization strings.' },
  { path: 'src/i18n/sw.rs', group: 'Rust Modules', content: i18nSwRsRaw, summary: 'Kiswahili localization strings.' },
  { path: 'src/i18n/uk.rs', group: 'Rust Modules', content: i18nUkRsRaw, summary: 'Українська localization strings.' },
  { path: 'src/i18n/bg.rs', group: 'Rust Modules', content: i18nBgRsRaw, summary: 'Български localization strings.' },
  { path: 'src/i18n/sr.rs', group: 'Rust Modules', content: i18nSrRsRaw, summary: 'Српски localization strings.' },
  { path: 'src/i18n/ru.rs', group: 'Rust Modules', content: i18nRuRsRaw, summary: 'Русский localization strings.' },
  { path: 'src/i18n/be.rs', group: 'Rust Modules', content: i18nBeRsRaw, summary: 'Беларуская localization strings.' },
  { path: 'src/i18n/mk.rs', group: 'Rust Modules', content: i18nMkRsRaw, summary: 'Македонски localization strings.' },
  { path: 'src/i18n/el.rs', group: 'Rust Modules', content: i18nElRsRaw, summary: 'Ελληνικά localization strings.' },
  { path: 'src/i18n/hy.rs', group: 'Rust Modules', content: i18nHyRsRaw, summary: 'Հայերեն localization strings.' },
  { path: 'src/i18n/ka.rs', group: 'Rust Modules', content: i18nKaRsRaw, summary: 'ქართული localization strings.' },
  {
    path: 'examples/epubcheck_export.rs',
    group: 'Rust Modules',
    content: epubcheckExportRsRaw,
    summary: 'Zero-dependency CI example converting a sample EPUB into JPEG, WebP, PNG, and full-options WebP outputs for EPUBCheck 5.4.0 validation.',
  },
  {
    path: 'tests/app_tests.rs',
    group: 'Standalone Tests',
    content: appTestsRsRaw,
    summary: '54 tests: bundled fonts/licenses/DMG bg, 13 Lucide icons, app icon + multi-res icon.ico, contrast, red heart, compact copyable console, summaries, asset hygiene, strict lockfile & rustArchive sync (incl. examples/), Windows & Linux AppImage packaging hygiene, worker parallelism/key-release/intermediate progress/preview cache/cancel/disconnect/drop-detach recovery, queue cap, queue_cli_files, amber warning tint & progress reset, output collisions, atomic/I/O-failure settings save, and accessibility/disabled-zoom guards.',
  },
  {
    path: 'tests/cli_tests.rs',
    group: 'Standalone Tests',
    content: cliTestsRsRaw,
    summary: '6 tests: headless CLI wants_cli/flag aliases, --flag=value inline options & all Settings flags, -- separator, usage/quality/inline-bool/missing-output-dir errors, --no-suffix/--lossless WebP, partial batch failure (exit 1), and end-to-end optimize without the GUI feature.',
  },
  {
    path: 'tests/common/mod.rs',
    group: 'Standalone Tests',
    content: commonModTestsRsRaw,
    summary: 'Shared integration test helpers (tiny_png, build_synthetic_epub, write_custom_epub).',
  },
  {
    path: 'tests/corpus_tests.rs',
    group: 'Standalone Tests',
    content: corpusTestsRsRaw,
    summary: '6 tests: 132-book 44-language open-source EPUB corpus inventory, license check, OCF/mimetype checks, pipeline conversion, JPEG/PNG & E-Ink grayscale.',
  },
  {
    path: 'tests/css_cleanup_tests.rs',
    group: 'Standalone Tests',
    content: cssCleanupTestsRsRaw,
    summary: '32 tests: embedded font removal (incl. quoted font-family, parens preservation, trailing comment after !important, external/data-URI preservation, quick-xml encryption.xml with leading comment), reflow CSS cleanup (incl. nesting depth cap, paren/bracket tracking, SVG styles, OPF comments & CDATA), strip_css_comments scanner (strings, escapes, UTF-8, unclosed tails), CRLF handling, comments/escaped quotes, short <style> blocks, quote-aware <link> with entity-decoded href, .xml <?xml-stylesheet?>, XML-entity class/id matching, empty @supports, @import cycles, commented <style> skipping, and non-UTF-8/script fail-closed guards.',
  },
  {
    path: 'tests/html_cleanup_tests.rs',
    group: 'Standalone Tests',
    content: htmlCleanupTestsRsRaw,
    summary: '27 tests: standard <img> alt cleanup (meaningful alt preserved, filename-like alt & empty unquoted alt= removed), CRLF handling, comment/CDATA/<style>/<script>/PI/protected-stack state-machine protection (incl. backtick fallback), 6-entity case-insensitive repair (incl. URL skipping, underscore boundaries & consecutive entities), invisible chars/ligatures/tabs/NBSP, and category toggles.',
  },
  {
    path: 'tests/i18n_tests.rs',
    group: 'Standalone Tests',
    content: i18nTestsRsRaw,
    summary: '12 tests: 96-field Translations + exhaustive extra.rs helpers/summaries/localized error labels/numeric parity across 44 languages, AppTheme labels, unique codes/hearts, AppleLanguages/POSIX/Windows UTF-16 locale parsing, and priority/fallback.',
  },
  {
    path: 'tests/imaging_tests.rs',
    group: 'Standalone Tests',
    content: imagingTestsRsRaw,
    summary: '25 tests: bounded decoding, GIF header limits, animated GIF/WebP, multi-page TIFF & 16-bit PNG detection/preservation with warnings, ImageTraits helpers, ensure_image_format_matches_extension, convert_entries_cancellable & TargetExists error codes, EXIF orientation, WebP/JPEG/PNG fast-path encoding, NaN WebP quality rejection, 4-level grayscale, TIFF magic/tag-262/cycle & multi-SOF JPEG detection, proportional resize, limits=None, case-only rename, corrupt bytes, and APFS target collisions.',
  },
  {
    path: 'tests/pipeline_process_tests.rs',
    group: 'Standalone Tests',
    content: pipelineProcessTestsRsRaw,
    summary: '28 tests: end-to-end EPUB optimization, missing/malformed container.xml MissingContainer errors, directory Stored ZIP compression & extraction pre-cancel, fail-fast/canonical same-path refusal, ZIP bomb ratio limits, large passthrough spooling & archive shape caps, parallel conversion determinism/cancellation, BOM vs XML encoding mismatch, UTF-16 transcoding, UTF-32 BOM rejection, typed error codes & pre-cancel checks, uppercase CONTENT.OPF, auto OS junk scrubbing + opt-in unused CSS cleanup, CRLF handling, and animated GIF preservation.',
  },
  {
    path: 'tests/pipeline_validator_tests.rs',
    group: 'Standalone Tests',
    content: pipelineValidatorTestsRsRaw,
    summary: '28 tests: Sigil-inspired validator checks across bounded mimetype/dir rejection/entries, CRC-corrupt binary & truncated preserved image rejection (incl. BMP bfSize & TIFF IFD bounds), XML nesting depth cap, fuzz seed corpus presence, UTF-8/XML/XHTML (incl. HTML void tags, xml:id, query fragments), OPF/nested metadata/spine/toc/cover/guide, broken fragment & missing metadata rejection, quote-aware CSS ref & image-set() extraction, SVG/SMIL/script bodies, uppercase CONTENT.OPF, and POSIX/Windows traversal rejections.',
  },
  {
    path: 'tests/property_tests.rs',
    group: 'Standalone Tests',
    content: propertyTestsRsRaw,
    summary: '6 tests (1 proptest! block): property-based checks for href relative/resolve round-trip & root-escape, alt cleanup idempotence, strip_css_comments idempotence, and Unicode NFC/NFD & case-folded collision_key invariants.',
  },
  {
    path: 'tests/resources_tests.rs',
    group: 'Standalone Tests',
    content: resourcesTestsRsRaw,
    summary: '38 tests: OS junk detection & removal, uppercase OPF, section-scoped OPF parsing, self-closing <manifest/> expansion, XML entity decoding in refs/covers, CSS quoted-string safety, quoted `>` in OPF items & non-UTF-8 UnsupportedEncoding rejection, manifest close tag variants, O(N) length-bucketed dedup, image/non-image & external-item ID collision handling, inline script protection, multi-script URI resolution, escaping rejections, fail-closed guards, and cover/nav protection.',
  },
  {
    path: 'tests/types_tests.rs',
    group: 'Standalone Tests',
    content: typesTestsRsRaw,
    summary: '20 tests: OutputFormat, AppTheme keys & labels, ErrorCode::ALL invariants & Display/source, Stats/Settings defaults (incl. CRLF), Settings validation & CleanCategories::get_mut, checked settings & error source chaining, validate_dimensions_localized, dimension bounds, E-Ink presets, cross-platform settings path resolution, Greek/Cyrillic collision_key folding, atomic save_prefs_to, unknown-key preservation (last-wins duplicate collapse) & duplicate-key warnings, 64 KiB prefs read cap, and partial/corrupt prefs persistence.',
  },
  {
    path: 'README.md',
    group: 'Manifest & Docs',
    content: readmeMdRaw,
    summary: 'GitHub documentation for Nuflow v0.13.0 (macOS, Windows 11 & Linux AppImage support, Inno Setup installer, OS junk/unused CSS cleanups, 44-language parity, multi-platform CI & releases, 282 integration + 9 cross-platform / 10 Linux / 13 macOS inline unit tests, MIT).',
  },
  {
    path: 'USER_GUIDE.md',
    group: 'Manifest & Docs',
    content: userGuideMdRaw,
    summary: 'Detailed end-user guide: macOS, Windows 11 & Linux AppImage installation, scrollable queue, image formats, cleanups, tooltips, Settings, and validation.',
  },
  {
    path: 'CHANGELOG.md',
    group: 'Manifest & Docs',
    content: changelogMdRaw,
    summary: 'Release changelog covering v0.9.0 through v0.13.0.',
  },
  {
    path: 'LICENSE',
    group: 'Manifest & Docs',
    content: licenseRaw,
    summary: 'MIT License for Nuflow - EPUB Optimizer.',
  },
  {
    path: 'SKILL.md',
    group: 'Manifest & Docs',
    content: skillMdRaw,
    summary: 'Synchronized maintainer skill documenting macOS, Windows 11 & Linux AppImage support, Inno Setup installer, CI/release workflows, and 282 integration + 9 cross-platform / 10 Linux / 13 macOS inline unit tests.',
  },
  {
    path: 'scripts/build-universal.sh',
    group: 'Manifest & Docs',
    content: buildUniversalShRaw,
    summary: 'macOS E-Ink .dmg builder deriving version from Cargo.toml (warning-free packaging, diskutil eject, universal/arm64/x86_64 DMGs).',
  },
  {
    path: 'scripts/build-windows.ps1',
    group: 'Manifest & Docs',
    content: buildWindowsPs1Raw,
    summary: 'Windows x64 builder producing portable ZIP, Inno Setup .exe installer, and SHA-256 checksums.',
  },
  {
    path: 'installer/windows/nuflow.iss',
    group: 'Manifest & Docs',
    content: nuflowIssRaw,
    summary: 'Inno Setup 6 script defining the standard Windows 11 x64 setup installer (21 languages, LZMA2/max, per-user or all-users).',
  },
  {
    path: 'scripts/build-linux.sh',
    group: 'Manifest & Docs',
    content: buildLinuxShRaw,
    summary: 'Linux AppImage builder (x86_64 & aarch64) staging AppRun, .desktop, and assets/icon.png via appimagetool.',
  },
  {
    path: 'installer/linux/io.github.rustednewfie.nuflow-epub-optimizer.desktop',
    group: 'Manifest & Docs',
    content: nuflowDesktopRaw,
    summary: 'Freedesktop .desktop launcher entry for Linux AppImage desktop integration and EPUB MIME association.',
  },
  {
    path: 'scripts/check-version-sync.sh',
    group: 'Manifest & Docs',
    content: checkVersionSyncShRaw,
    summary: 'Cross-file version sync (Cargo, lockfiles, package.json, nuflow.iss, docs) and Windows/Linux asset presence guard run in CI.',
  },
  {
    path: 'scripts/generate-corpus.py',
    group: 'Manifest & Docs',
    content: generateCorpusPyRaw,
    summary: 'Python generator script creating the 132 public-domain multilingual EPUB test fixtures across 44 languages.',
  },
  {
    path: 'scripts/generate-preview-locales.py',
    group: 'Manifest & Docs',
    content: generatePreviewLocalesPyRaw,
    summary: 'Generates and drift-checks .preview/src/lib/locales.generated.json from src/i18n/*.rs (44 languages).',
  },
  {
    path: 'package.json',
    group: 'Manifest & Docs',
    content: packageJsonRaw,
    summary: 'Web preview package manifest and npm scripts.',
  },
  {
    path: 'Cargo.lock',
    group: 'Manifest & Docs',
    content: cargoLockRaw,
    summary: 'Pinned Cargo dependency lockfile for reproducible --locked builds.',
  },
  {
    path: 'package-lock.json',
    group: 'Manifest & Docs',
    content: packageLockJsonRaw,
    summary: 'Pinned npm dependency lockfile for reproducible npm ci preview builds.',
  },
  {
    path: '.github/workflows/ci.yml',
    group: 'Manifest & Docs',
    content: ciWorkflowYmlRaw,
    summary: 'GitHub Actions CI running macOS, Windows & Linux (x86_64/aarch64) Rust fmt/check/test/clippy, script checks, version sync, and web preview lint/build.',
  },
  {
    path: '.github/workflows/release.yml',
    group: 'Manifest & Docs',
    content: releaseWorkflowYmlRaw,
    summary: 'On-demand GitHub Release workflow packaging 3 macOS DMGs + Windows Setup .exe + portable ZIP + 2 Linux AppImages + unified SHA256SUMS.txt.',
  },
  {
    path: '.github/workflows/nightly-macos.yml',
    group: 'Manifest & Docs',
    content: nightlyMacosYmlRaw,
    summary: 'Scheduled nightly macOS DMG build storing artifacts for release promotion.',
  },
  {
    path: '.github/workflows/dependabot-auto-merge.yml',
    group: 'Manifest & Docs',
    content: dependabotAutoMergeYmlRaw,
    summary: 'Auto-merges patch-level Dependabot PRs after CI passes.',
  },
  {
    path: 'fuzz/Cargo.toml',
    group: 'Manifest & Docs',
    content: fuzzCargoTomlRaw,
    summary: 'Nightly cargo-fuzz crate manifest for the 5 parser/pipeline fuzz targets.',
  },
  {
    path: 'fuzz/fuzz_targets/css_cleanup.rs',
    group: 'Manifest & Docs',
    content: fuzzCssCleanupRsRaw,
    summary: 'Fuzz target exercising CSS layout/unused-CSS cleanup.',
  },
  {
    path: 'fuzz/fuzz_targets/html_cleanup.rs',
    group: 'Manifest & Docs',
    content: fuzzHtmlCleanupRsRaw,
    summary: 'Fuzz target exercising HTML cleanup and entity repair.',
  },
  {
    path: 'fuzz/fuzz_targets/imaging_detect.rs',
    group: 'Manifest & Docs',
    content: fuzzImagingDetectRsRaw,
    summary: 'Fuzz target exercising image trait/EXIF/TIFF header scanners.',
  },
  {
    path: 'fuzz/fuzz_targets/opf_validate.rs',
    group: 'Manifest & Docs',
    content: fuzzOpfValidateRsRaw,
    summary: 'Fuzz target exercising OPF resolution and pipeline::validate().',
  },
  {
    path: 'fuzz/fuzz_targets/zip_entries.rs',
    group: 'Manifest & Docs',
    content: fuzzZipEntriesRsRaw,
    summary: 'Fuzz target exercising ZIP entry ingestion with RAII temp cleanup.',
  },
  {
    path: 'tests/corpus/CORPUS.md',
    group: 'Manifest & Docs',
    content: corpusMdRaw,
    summary: 'Catalog of all 132 open-source/public-domain EPUB test books across 44 languages.',
  },
  {
    path: 'tests/corpus/LICENSE-CORPUS.md',
    group: 'Manifest & Docs',
    content: licenseCorpusMdRaw,
    summary: 'Public Domain / CC0 license declaration for the 132-book EPUB test corpus.',
  },
  {
    path: 'assets/FONT-LICENSE.txt',
    group: 'Manifest & Docs',
    content: fontLicenseRaw,
    summary: 'Bitter Pro (SIL OFL 1.1) & DejaVu Sans font licenses (both TTFs are included automatically in the ZIP).',
  },
  {
    path: 'assets/LUCIDE-LICENSE.txt',
    group: 'Manifest & Docs',
    content: lucideLicenseRaw,
    summary: 'Lucide Icons ISC license & attribution (13 crisp 64x64 PNG icons included in the ZIP).',
  },
];

const BINARY_ASSETS: ReadonlyArray<{ path: string; url: string }> = [
  { path: 'assets/BitterPro-Regular.ttf', url: bitterProRegularUrl },
  { path: 'assets/BitterPro-Bold.ttf', url: bitterProBoldUrl },
  { path: 'assets/DejaVuSans.ttf', url: dejaVuSansUrl },
  { path: 'assets/icons/book.png', url: iconBookUrl },
  { path: 'assets/icons/settings.png', url: iconSettingsUrl },
  { path: 'assets/icons/about.png', url: iconAboutUrl },
  { path: 'assets/icons/add_files.png', url: iconAddFilesUrl },
  { path: 'assets/icons/clear.png', url: iconClearUrl },
  { path: 'assets/icons/image_resizer.png', url: iconImageResizerUrl },
  { path: 'assets/icons/layout.png', url: iconLayoutUrl },
  { path: 'assets/icons/folder.png', url: iconFolderUrl },
  { path: 'assets/icons/preview.png', url: iconPreviewUrl },
  { path: 'assets/icons/compress.png', url: iconCompressUrl },
  { path: 'assets/icons/translate.png', url: iconTranslateUrl },
  { path: 'assets/icons/sliders.png', url: iconSlidersUrl },
  { path: 'assets/icons/sparkles.png', url: iconSparklesUrl },
  { path: 'assets/icon.png', url: iconPngUrl },
  { path: 'assets/icon.ico', url: iconIcoUrl },
  { path: 'assets/dmg_background.png', url: dmgBackgroundUrl },
  ...Object.entries(corpusEpubGlob).map(([rawPath, url]) => ({
    path: rawPath.replace(/^\.\.\/\.\.\/\.\.\//, ''),
    url,
  })),
];

export async function downloadRustSourceArchive(): Promise<void> {
  const zip = new JSZip();
  for (const f of RUST_FILES) {
    zip.file(
      f.path,
      f.content,
      f.path.endsWith('.sh') ? { unixPermissions: '755' } : undefined,
    );
  }
  await Promise.all(
    BINARY_ASSETS.map(async (asset) => {
      const res = await fetch(asset.url);
      if (!res.ok) {
        throw new Error(`Could not load bundled ${asset.path}`);
      }
      zip.file(asset.path, new Uint8Array(await res.arrayBuffer()));
    }),
  );

  const blob = await zip.generateAsync({ type: 'blob', platform: 'UNIX' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = 'nuflow-epub-optimizer-v0.13.0-src.zip';
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
}
