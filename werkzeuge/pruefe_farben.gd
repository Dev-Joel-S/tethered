extends SceneTree
## Prüft, dass nur der Faden rot ist: Grafiken, Farbpaletten und Farbwerte in Szenen und Rust-Code.
##
## godot --headless --path . -s werkzeuge/pruefe_farben.gd

## Ab hier behandelt die Nachbearbeitung eine Farbe als Faden.
const GRENZE := 0.14
const ERLAUBT: Array[String] = ["rust/src/faden.rs", "rust/src/cutscenes/faden_nah.rs", "assets/grafik/icon.png"]
const ENDUNGEN: Array[String] = ["tres", "tscn", "gd", "rs"]
## Hier liegen keine eigenen Farben. Die Bilder im Menübuch sind Fotos aus dem Spiel, da hängt der Faden mit drauf.
const UEBERGEHEN: Array[String] = ["tests", "rust/target", "builds", "assets/grafik/quellen"]

var _treffer := 0


func _initialize() -> void:
	var bilder: Array[String] = []
	_sammle("res://assets", ["png"], bilder)
	for pfad in bilder:
		_pruefe_bild(pfad)
	var texte: Array[String] = []
	_sammle("res://", ENDUNGEN, texte)
	for pfad in texte:
		_pruefe_text(pfad)
	print("%d Bilder und %d Dateien geprüft, %d Treffer" % [bilder.size(), texte.size(), _treffer])
	quit(1 if _treffer > 0 else 0)


## Alle Dateien mit diesen Endungen, auch in Unterordnern. Versteckte Ordner zählen nicht.
func _sammle(ordner: String, endungen: Array[String], aus: Array[String]) -> void:
	for datei in DirAccess.get_files_at(ordner):
		var pfad := ordner.path_join(datei)
		if datei.get_extension() in endungen and _kurz(pfad) not in ERLAUBT:
			aus.append(pfad)
	for unter in DirAccess.get_directories_at(ordner):
		var pfad := ordner.path_join(unter)
		if not unter.begins_with(".") and _kurz(pfad) not in UEBERGEHEN:
			_sammle(pfad, endungen, aus)


func _kurz(pfad: String) -> String:
	return pfad.trim_prefix("res://")


func _melde(pfad: String, was: String) -> void:
	_treffer += 1
	print("ROT: %s %s" % [_kurz(pfad), was])


func _pruefe_bild(pfad: String) -> void:
	# Direkt aus der Datei, damit auch Bilder zählen, die Godot noch nicht importiert hat.
	var bild := Image.new()
	if bild.load_png_from_buffer(FileAccess.get_file_as_bytes(pfad)) != OK:
		_melde(pfad, "lässt sich nicht lesen")
		return
	bild.convert(Image.FORMAT_RGBA8)
	var d := bild.get_data()
	var anzahl := 0
	var spitze := 0
	var grenze := GRENZE * 255.0
	for i in range(0, d.size(), 4):
		var rot := d[i] - maxi(d[i + 1], d[i + 2])
		if rot > grenze and d[i + 3] > 25:
			anzahl += 1
			spitze = maxi(spitze, rot)
	if anzahl > 0:
		_melde(pfad, "%d Pixel, Spitze %.2f" % [anzahl, spitze / 255.0])


func _pruefe_text(pfad: String) -> void:
	var muster := RegEx.create_from_string("Color(?:::from_rgba?)?\\(\\s*([\\d.]+),\\s*([\\d.]+),\\s*([\\d.]+)")
	for fund in muster.search_all(FileAccess.get_file_as_string(pfad)):
		var r := fund.get_string(1).to_float()
		var g := fund.get_string(2).to_float()
		var b := fund.get_string(3).to_float()
		if r - maxf(g, b) > GRENZE:
			_melde(pfad, "(%s, %s, %s)" % [r, g, b])
