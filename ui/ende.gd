extends CanvasLayer
## Der Titel am Ende des Abschnitts, danach „Von vorn“ und „Beenden“.

signal weiter(szenenname: String, farbe: Color, raus: float, rein: float)

const TITEL := "Tethered"
const GROSS := 40
const HELL := Color(0.92, 0.94, 0.93)
const MATT := Color(0.46, 0.52, 0.56)
## Dieser Buchstabe hängt an nichts.
const LOSE := 4

var _wahl := 0
var _offen := false

@onready var _auswahl: VBoxContainer = $Auswahl


func _ready() -> void:
	Klang.umgebung("wind_schleife", 5.0, -8.0)
	Klang.spiele("schluss", -6.0)
	_titel()
	_auswahl.modulate.a = 0.0
	_zeigen()
	await create_tween().tween_interval(4.0).finished
	_offen = true
	create_tween().tween_property(_auswahl, "modulate:a", 1.0, 1.2)


func _titel() -> void:
	var schrift := ThemeDB.get_project_theme().default_font
	var gesamt := schrift.get_string_size(TITEL, HORIZONTAL_ALIGNMENT_LEFT, -1, GROSS).x
	var x := roundf(240.0 - gesamt / 2.0)
	for i in TITEL.length():
		var breit := schrift.get_string_size(TITEL[i], HORIZONTAL_ALIGNMENT_LEFT, -1, GROSS).x
		var b := Label.new()
		b.text = TITEL[i]
		b.add_theme_font_size_override("font_size", GROSS)
		b.add_theme_color_override("font_color", HELL)
		b.position = Vector2(x, 84.0)
		$Titel.add_child(b)
		if i == LOSE:
			_fallen(b)
		else:
			var f: Faden = (load("res://faden/faden.tscn") as PackedScene).instantiate()
			f.laenge = 160.0
			f.spannung = 0.35 + 0.08 * (i % 3)
			f.verblassen_ab = 0.3
			f.z_index = 1
			# Oberkante des Buchstabens: Kleine beginnen tiefer als große.
			var oben := 92.0 if TITEL[i] in "Tthd" else 100.0
			f.position = Vector2(x + _aufhaengung(TITEL[i]), oben)
			$Titel.add_child(f)
		x += breit


## Dort sitzt der Faden, gemessen von der linken Kante des Buchstabens.
func _aufhaengung(zeichen: String) -> float:
	match zeichen:
		"T": return 10.0
		"h": return 2.0
		"t": return 6.0
		"d": return 14.0
		"r": return 6.0
	return 8.0


## Der lose Buchstabe rutscht ein Stück ab und bleibt schief stehen.
func _fallen(b: Label) -> void:
	var t := create_tween()
	t.tween_interval(1.9)
	t.tween_property(b, "position:y", b.position.y + 8.0, 0.35).set_trans(Tween.TRANS_BOUNCE).set_ease(Tween.EASE_OUT)


func _process(_delta: float) -> void:
	if not _offen or get_tree().paused:
		return
	if Input.is_action_just_pressed("auswahl_hoch") or Input.is_action_just_pressed("auswahl_runter"):
		_wahl = 1 - _wahl
		_zeigen()
		Klang.spiele("auswahl", -14.0)
	elif Input.is_action_just_pressed("bestaetigen"):
		_offen = false
		Klang.spiele("gewaehlt", -12.0)
		weiter.emit("anfang" if _wahl == 0 else "beenden", Color.BLACK, 1.2, 2.5)


func _zeigen() -> void:
	for i in _auswahl.get_child_count():
		(_auswahl.get_child(i) as Label).modulate = HELL if i == _wahl else MATT
