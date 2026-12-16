import JSZip from 'jszip';
import cargoTomlRaw from '../../rust-project/Cargo.toml?raw';
import libRsRaw from '../../rust-project/src/lib.rs?raw';
import mainRsRaw from '../../rust-project/src/main.rs?raw';
import appRsRaw from '../../rust-project/src/app.rs?raw';
import typesRsRaw from '../../rust-project/src/types.rs?raw';
import menuRsRaw from '../../rust-project/src/menu.rs?raw';
import imagingRsRaw from '../../rust-project/src/imaging.rs?raw';
import htmlCleanupRsRaw from '../../rust-project/src/html_cleanup.rs?raw';
import cssCleanupRsRaw from '../../rust-project/src/css_cleanup.rs?raw';
import resourcesRsRaw from '../../rust-project/src/resources.rs?raw';
import pipelineRsRaw from '../../rust-project/src/pipeline.rs?raw';
import i18nModRsRaw from '../../rust-project/src/i18n/mod.rs?raw';
import appTestsRsRaw from '../../rust-project/tests/app_tests.rs?raw';
import cssCleanupTestsRsRaw from '../../rust-project/tests/css_cleanup_tests.rs?raw';
import htmlCleanupTestsRsRaw from '../../rust-project/tests/html_cleanup_tests.rs?raw';
import i18nTestsRsRaw from '../../rust-project/tests/i18n_tests.rs?raw';
import imagingTestsRsRaw from '../../rust-project/tests/imaging_tests.rs?raw';
import pipelineTestsRsRaw from '../../rust-project/tests/pipeline_tests.rs?raw';
import resourcesTestsRsRaw from '../../rust-project/tests/resources_tests.rs?raw';
import typesTestsRsRaw from '../../rust-project/tests/types_tests.rs?raw';
import i18nEnRsRaw from '../../rust-project/src/i18n/en.rs?raw';
import i18nEsRsRaw from '../../rust-project/src/i18n/es.rs?raw';
import i18nFrRsRaw from '../../rust-project/src/i18n/fr.rs?raw';
import i18nPtRsRaw from '../../rust-project/src/i18n/pt.rs?raw';
import i18nDeRsRaw from '../../rust-project/src/i18n/de.rs?raw';
import i18nTrRsRaw from '../../rust-project/src/i18n/tr.rs?raw';
import i18nPlRsRaw from '../../rust-project/src/i18n/pl.rs?raw';
import i18nCsRsRaw from '../../rust-project/src/i18n/cs.rs?raw';
import i18nSvRsRaw from '../../rust-project/src/i18n/sv.rs?raw';
import i18nFiRsRaw from '../../rust-project/src/i18n/fi.rs?raw';
import i18nNbRsRaw from '../../rust-project/src/i18n/nb.rs?raw';
import i18nDaRsRaw from '../../rust-project/src/i18n/da.rs?raw';
import i18nSkRsRaw from '../../rust-project/src/i18n/sk.rs?raw';
import i18nSlRsRaw from '../../rust-project/src/i18n/sl.rs?raw';
import i18nHrRsRaw from '../../rust-project/src/i18n/hr.rs?raw';
import i18nItRsRaw from '../../rust-project/src/i18n/it.rs?raw';
import i18nNlRsRaw from '../../rust-project/src/i18n/nl.rs?raw';
import i18nHuRsRaw from '../../rust-project/src/i18n/hu.rs?raw';
import i18nRoRsRaw from '../../rust-project/src/i18n/ro.rs?raw';
import i18nLtRsRaw from '../../rust-project/src/i18n/lt.rs?raw';
import i18nLvRsRaw from '../../rust-project/src/i18n/lv.rs?raw';
import i18nEtRsRaw from '../../rust-project/src/i18n/et.rs?raw';
import i18nIsRsRaw from '../../rust-project/src/i18n/is.rs?raw';
import i18nCaRsRaw from '../../rust-project/src/i18n/ca.rs?raw';
import i18nEuRsRaw from '../../rust-project/src/i18n/eu.rs?raw';
import i18nGlRsRaw from '../../rust-project/src/i18n/gl.rs?raw';
import i18nCyRsRaw from '../../rust-project/src/i18n/cy.rs?raw';
import i18nGaRsRaw from '../../rust-project/src/i18n/ga.rs?raw';
import i18nMtRsRaw from '../../rust-project/src/i18n/mt.rs?raw';
import i18nSqRsRaw from '../../rust-project/src/i18n/sq.rs?raw';
import i18nViRsRaw from '../../rust-project/src/i18n/vi.rs?raw';
import i18nIdRsRaw from '../../rust-project/src/i18n/id.rs?raw';
import i18nMsRsRaw from '../../rust-project/src/i18n/ms.rs?raw';
import i18nFilRsRaw from '../../rust-project/src/i18n/fil.rs?raw';
import i18nSwRsRaw from '../../rust-project/src/i18n/sw.rs?raw';
import i18nUkRsRaw from '../../rust-project/src/i18n/uk.rs?raw';
import i18nBgRsRaw from '../../rust-project/src/i18n/bg.rs?raw';
import i18nSrRsRaw from '../../rust-project/src/i18n/sr.rs?raw';
import i18nRuRsRaw from '../../rust-project/src/i18n/ru.rs?raw';
import i18nBeRsRaw from '../../rust-project/src/i18n/be.rs?raw';
import i18nMkRsRaw from '../../rust-project/src/i18n/mk.rs?raw';
import i18nElRsRaw from '../../rust-project/src/i18n/el.rs?raw';
import i18nHyRsRaw from '../../rust-project/src/i18n/hy.rs?raw';
import i18nKaRsRaw from '../../rust-project/src/i18n/ka.rs?raw';
import readmeMdRaw from '../../rust-project/README.md?raw';
import userGuideMdRaw from '../../rust-project/USER_GUIDE.md?raw';
import changelogMdRaw from '../../rust-project/CHANGELOG.md?raw';
import licenseRaw from '../../rust-project/LICENSE?raw';
import skillMdRaw from '../../rust-project/SKILL.md?raw';
import fontLicenseRaw from '../../rust-project/assets/FONT-LICENSE.txt?raw';
import arcticonsLicenseRaw from '../../rust-project/assets/ARCTICONS-LICENSE.txt?raw';
import dejaVuSansUrl from '../../rust-project/assets/DejaVuSans.ttf?url';
import iconEbookConverterUrl from '../../rust-project/assets/icons/ebook_converter.png?url';
import iconBookUrl from '../../rust-project/assets/icons/book.png?url';
import iconSettingsUrl from '../../rust-project/assets/icons/settings.png?url';
import iconAboutUrl from '../../rust-project/assets/icons/about.png?url';
import iconAddFilesUrl from '../../rust-project/assets/icons/add_files.png?url';
import iconClearUrl from '../../rust-project/assets/icons/clear.png?url';
import iconImageConverterUrl from '../../rust-project/assets/icons/image_converter.png?url';
import iconImageResizerUrl from '../../rust-project/assets/icons/image_resizer.png?url';
import iconFontsUrl from '../../rust-project/assets/icons/fonts.png?url';
import iconLayoutUrl from '../../rust-project/assets/icons/layout.png?url';
import iconCleanUrl from '../../rust-project/assets/icons/clean.png?url';
import iconFolderUrl from '../../rust-project/assets/icons/folder.png?url';
import iconPreviewUrl from '../../rust-project/assets/icons/preview.png?url';
import iconCompressUrl from '../../rust-project/assets/icons/compress.png?url';
import iconTranslateUrl from '../../rust-project/assets/icons/translate.png?url';
import buildUniversalShRaw from '../../rust-project/scripts/build-universal.sh?raw';

export interface RustFileEntry {
  path: string;
  group: 'Manifest & Docs' | 'Rust Modules' | 'Standalone Tests';
  content: string;
  summary: string;
}

export const RUST_FILES: RustFileEntry[] = [
  {
    path: 'Cargo.toml',
    group: 'Manifest & Docs',
    content: cargoTomlRaw,
    summary: 'Nuflow - EPUB Optimizer v0.9.8 manifest ([lib] + [[bin]]), MIT license, bundle metadata, and muda.',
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
    summary: 'Thin binary launcher delegating to nuflow_epub_optimizer::app::run().',
  },
  {
    path: 'src/app.rs',
    group: 'Rust Modules',
    content: appRsRaw,
    summary: 'egui GUI shell, 44-language UI, 25 hover tooltips, 15 Arcticons E-Ink icons, painted flags, Settings/About.',
  },
  {
    path: 'src/types.rs',
    group: 'Rust Modules',
    content: typesRsRaw,
    summary: 'OutputFormat, Settings, Stats, Entry, 240-4320x320-7680 dimension validation, and saved prefs.',
  },
  {
    path: 'src/menu.rs',
    group: 'Rust Modules',
    content: menuRsRaw,
    summary: 'Localized macOS native application menu (About/Settings/Hide/Quit Nuflow - EPUB Optimizer, Edit, Window).',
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
    summary: 'Remove embedded fonts (default ON) and drop fixed/flex/grid layout CSS that breaks reflow.',
  },
  {
    path: 'src/resources.rs',
    group: 'Rust Modules',
    content: resourcesRsRaw,
    summary: 'Path-aware URI rewriting, EPUB2/3 cover & guide protection, and OPF manifest reconciliation.',
  },
  {
    path: 'src/pipeline.rs',
    group: 'Rust Modules',
    content: pipelineRsRaw,
    summary: 'ZIP processing and Sigil-inspired EPUB validator (XML/OPF/spine/cover/broken links).',
  },
  {
    path: 'src/i18n/mod.rs',
    group: 'Rust Modules',
    content: i18nModRsRaw,
    summary: '44-language registry, macOS/POSIX system locale detector, and 106-field Translations schema with tooltips.',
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
    path: 'tests/app_tests.rs',
    group: 'Standalone Tests',
    content: appTestsRsRaw,
    summary: '5 tests: DejaVuSans.ttf & 15 Arcticons PNGs/license, Polish queue/folder scan, and Settings persistence.',
  },
  {
    path: 'tests/css_cleanup_tests.rs',
    group: 'Standalone Tests',
    content: cssCleanupTestsRsRaw,
    summary: '3 tests: embedded font removal, non-ASCII reflow CSS cleanup, and order-independent viewport removal.',
  },
  {
    path: 'tests/html_cleanup_tests.rs',
    group: 'Standalone Tests',
    content: htmlCleanupTestsRsRaw,
    summary: '9 tests: standard <img> alt cleanup, nested <pre><code>/<script/> protection, and category toggles.',
  },
  {
    path: 'tests/i18n_tests.rs',
    group: 'Standalone Tests',
    content: i18nTestsRsRaw,
    summary: '2 tests: 106-field 44-language translation/tooltip completeness and AppleLanguages/POSIX locale parsing.',
  },
  {
    path: 'tests/imaging_tests.rs',
    group: 'Standalone Tests',
    content: imagingTestsRsRaw,
    summary: '4 tests: WebP/JPEG/PNG encoding, 4-level grayscale, proportional resize, and APFS target collisions.',
  },
  {
    path: 'tests/pipeline_tests.rs',
    group: 'Standalone Tests',
    content: pipelineTestsRsRaw,
    summary: '9 tests: end-to-end EPUB optimization, unquoted CSS/SVG rewrites, cover ID protection, and validation.',
  },
  {
    path: 'tests/resources_tests.rs',
    group: 'Standalone Tests',
    content: resourcesTestsRsRaw,
    summary: '11 tests: multi-script URI resolution, quoted/unquoted CSS url()/@import, cover protection, and OPF sync.',
  },
  {
    path: 'tests/types_tests.rs',
    group: 'Standalone Tests',
    content: typesTestsRsRaw,
    summary: '2 tests: 240-4320x320-7680 dimension bounds and persistent dimension/language prefs.',
  },
  {
    path: 'README.md',
    group: 'Manifest & Docs',
    content: readmeMdRaw,
    summary: 'Updated GitHub documentation for Nuflow - EPUB Optimizer v0.9.8 (44 languages, Arcticons, 45 tests, MIT).',
  },
  {
    path: 'USER_GUIDE.md',
    group: 'Manifest & Docs',
    content: userGuideMdRaw,
    summary: 'Detailed end-user guide: installation, image formats, cleanups, tooltips, Settings, and validation.',
  },
  {
    path: 'CHANGELOG.md',
    group: 'Manifest & Docs',
    content: changelogMdRaw,
    summary: 'Release changelog covering v0.9.0 through v0.9.8.',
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
    summary: 'Synchronized maintainer skill documenting modular architecture, Arcticons icons, 44-language tooltips, and 45 tests.',
  },
  {
    path: 'scripts/build-universal.sh',
    group: 'Manifest & Docs',
    content: buildUniversalShRaw,
    summary: 'macOS .dmg builder creating 3 Nuflow.app DMGs (universal, apple-silicon, intel) in dist/ for v0.9.8.',
  },
  {
    path: 'assets/FONT-LICENSE.txt',
    group: 'Manifest & Docs',
    content: fontLicenseRaw,
    summary: 'DejaVu Sans font license (assets/DejaVuSans.ttf is included automatically in the ZIP).',
  },
  {
    path: 'assets/ARCTICONS-LICENSE.txt',
    group: 'Manifest & Docs',
    content: arcticonsLicenseRaw,
    summary: 'Arcticons CC BY-SA 4.0 license & attribution (15 assets/icons/*.png files are included in the ZIP).',
  },
];

const BINARY_ASSETS: ReadonlyArray<{ path: string; url: string }> = [
  { path: 'assets/DejaVuSans.ttf', url: dejaVuSansUrl },
  { path: 'assets/icons/ebook_converter.png', url: iconEbookConverterUrl },
  { path: 'assets/icons/book.png', url: iconBookUrl },
  { path: 'assets/icons/settings.png', url: iconSettingsUrl },
  { path: 'assets/icons/about.png', url: iconAboutUrl },
  { path: 'assets/icons/add_files.png', url: iconAddFilesUrl },
  { path: 'assets/icons/clear.png', url: iconClearUrl },
  { path: 'assets/icons/image_converter.png', url: iconImageConverterUrl },
  { path: 'assets/icons/image_resizer.png', url: iconImageResizerUrl },
  { path: 'assets/icons/fonts.png', url: iconFontsUrl },
  { path: 'assets/icons/layout.png', url: iconLayoutUrl },
  { path: 'assets/icons/clean.png', url: iconCleanUrl },
  { path: 'assets/icons/folder.png', url: iconFolderUrl },
  { path: 'assets/icons/preview.png', url: iconPreviewUrl },
  { path: 'assets/icons/compress.png', url: iconCompressUrl },
  { path: 'assets/icons/translate.png', url: iconTranslateUrl },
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
  a.download = 'nuflow-epub-optimizer-v0.9.8-src.zip';
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
}
