class_name Blatt
extends RefCounted
## Baut aus einem Figurenblatt (PNG + JSON) fertige SpriteFrames.
## Zum Austauschen reicht es, PNG und JSON in assets/grafik/figuren/ zu ersetzen.

const ORDNER := "res://assets/grafik/figuren/"

static var _speicher: Dictionary = {}

var bilder: SpriteFrames
var breite: int
var hoehe: int
var versatz: Vector2
var _punkte: Dictionary = {}


static func lade(blattname: String) -> Blatt:
	if _speicher.has(blattname):
		return _speicher[blattname]
	var b := Blatt.new()
	b._lies(blattname)
	_speicher[blattname] = b
	return b


func _lies(blattname: String) -> void:
	var textur: Texture2D = load(ORDNER + blattname + ".png")
	var daten: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(ORDNER + blattname + ".json"))
	breite = int(daten["breite"])
	hoehe = int(daten["hoehe"])
	versatz = Vector2(-breite / 2.0, -(hoehe - float(daten["fuss"])))
	bilder = SpriteFrames.new()
	bilder.remove_animation(&"default")
	var bewegungen: Dictionary = daten["bewegungen"]
	for bewegung: String in bewegungen:
		var d: Dictionary = bewegungen[bewegung]
		bilder.add_animation(bewegung)
		bilder.set_animation_speed(bewegung, float(d["fps"]))
		bilder.set_animation_loop(bewegung, bool(d["schleife"]))
		for i in int(d["bilder"]):
			var teil := AtlasTexture.new()
			teil.atlas = textur
			teil.region = Rect2(i * breite, int(d["zeile"]) * hoehe, breite, hoehe)
			bilder.add_frame(bewegung, teil)
		_punkte[bewegung] = {"kopf": _liste(d["kopf"]), "hand": _liste(d["hand"])}


func _liste(roh: Array) -> PackedVector2Array:
	var aus := PackedVector2Array()
	for p: Array in roh:
		aus.append(Vector2(float(p[0]), float(p[1])))
	return aus


## Scheitel oder Hand im gegebenen Bild, relativ zu den Füßen.
func punkt(art: String, bewegung: StringName, bild: int, gespiegelt := false) -> Vector2:
	var liste: PackedVector2Array = _punkte[String(bewegung)][art]
	var p := liste[clampi(bild, 0, liste.size() - 1)]
	return Vector2(-p.x, p.y) if gespiegelt else p


func hat(bewegung: StringName) -> bool:
	return bilder.has_animation(bewegung)
