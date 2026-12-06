export type Language = 'en' | 'sv' | 'de'
export const names = { en: 'English', sv: 'Svenska', de: 'Deutsch' }
const en = {
  quality: 'Quality', balanced: 'Balanced', low: 'Low',
  about: 'About Shrink', description: 'Compress videos for the web. Your videos stay on this device.',
  drop: 'Drop videos or browse', add: 'Add more videos', ready: 'Drop to compress', language: 'Language',
  saveTo: 'Save to', same: 'Same folder as the video', choose: 'Choose output folder', reset: 'Use the video’s folder',
  videos: 'Video files', all: 'All files', waiting: 'Queued', encoding: 'Compressing', verifying: 'Checking video',
  saved: 'Saved', clear: 'Clear finished', show: 'Show in folder', error: 'Could not process video',
  input: 'Could not read this file', video: 'No video track found', folder: 'Output folder is unavailable',
  tools: 'The bundled video tools could not be started', encode: 'Compression failed', verify: 'The output video failed verification',
  save: 'Could not save the file', busy: 'Another video is being processed', cancelled: 'Cancelled', close: 'Dismiss'
}
const sv: typeof en = {
  quality: 'Kvalitet', balanced: 'Balanserad', low: 'Låg',
  about: 'Om Shrink', description: 'Komprimera videor för webben. Dina videor stannar på den här enheten.',
  drop: 'Släpp videor här eller välj filer', add: 'Lägg till fler videor', ready: 'Släpp för att komprimera', language: 'Språk',
  saveTo: 'Spara i', same: 'Samma mapp som videon', choose: 'Välj mapp för färdiga videor', reset: 'Använd videons mapp',
  videos: 'Videofiler', all: 'Alla filer', waiting: 'I kö', encoding: 'Komprimerar', verifying: 'Kontrollerar videon',
  saved: 'Sparad', clear: 'Rensa färdiga', show: 'Visa i mapp', error: 'Det gick inte att bearbeta videon',
  input: 'Det gick inte att läsa filen', video: 'Filen saknar videospår', folder: 'Målmappen är inte tillgänglig',
  tools: 'De medföljande videoverktygen kunde inte startas', encode: 'Komprimeringen misslyckades', verify: 'Den färdiga videon klarade inte kontrollen',
  save: 'Det gick inte att spara filen', busy: 'En annan video bearbetas', cancelled: 'Avbruten', close: 'Stäng'
}
const de: typeof en = {
  quality: 'Qualität', balanced: 'Ausgewogen', low: 'Niedrig',
  about: 'Über Shrink', description: 'Videos fürs Web komprimieren. Deine Videos bleiben auf diesem Gerät.',
  drop: 'Videos hier ablegen oder auswählen', add: 'Weitere Videos hinzufügen', ready: 'Zum Komprimieren loslassen', language: 'Sprache',
  saveTo: 'Speichern in', same: 'Im Ordner des Videos', choose: 'Zielordner auswählen', reset: 'Ordner des Videos verwenden',
  videos: 'Videodateien', all: 'Alle Dateien', waiting: 'In der Warteschlange', encoding: 'Wird komprimiert', verifying: 'Video wird geprüft',
  saved: 'Gespeichert', clear: 'Erledigte entfernen', show: 'Im Ordner anzeigen', error: 'Video konnte nicht verarbeitet werden',
  input: 'Datei konnte nicht gelesen werden', video: 'Keine Videospur gefunden', folder: 'Zielordner ist nicht verfügbar',
  tools: 'Die mitgelieferten Videowerkzeuge konnten nicht gestartet werden', encode: 'Komprimierung fehlgeschlagen', verify: 'Das erzeugte Video hat die Prüfung nicht bestanden',
  save: 'Datei konnte nicht gespeichert werden', busy: 'Ein anderes Video wird verarbeitet', cancelled: 'Abgebrochen', close: 'Schließen'
}
export const messages = { en, sv, de }
export type Message = keyof typeof en
