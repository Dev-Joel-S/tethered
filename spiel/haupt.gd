class_name Haupt
extends Node
## Einstieg. Lädt Gebiete und Cutscenes, blendet dazwischen, kümmert sich um Fenster und Pause.

## Reihenfolge des Abschnitts. In Testversionen springen die Zifferntasten hierher.
const SZENEN: Array[Dictionary] = [
	{"name": "wald", "pfad": "res://gebiete/wald.tscn"},
	{"name": "klippe", "pfad": "res://gebiete/wald.tscn", "einstieg": "klippe"},
	{"name": "sturz", "pfad": "res://cutscenes/sturz.tscn"},
	{"name": "aufprall", "pfad": "res://gebiete/leere.tscn"},
	{"name": "leere", "pfad": "res://gebiete/leere.tscn", "einstieg": "leere"},
	{"name": "verfall", "pfad": "res://gebiete/verfall.tscn"},
	{"name": "haeuser", "pfad": "res://gebiete/haeuser.tscn"},
	{"name": "stadt", "pfad": "res://gebiete/stadt.tscn"},
	{"name": "ende", "pfad": "res://ui/ende.tscn"},
]

@export var start := "wald"

var aktuell: Node
var aktueller_name := ""
var _wechselt := false

@onready var _buehne: Node = $Buehne
@onready var _blende: ColorRect = $Blende/Flaeche
@onready var _pause: Pause = $Pause


func _ready() -> void:
	get_tree().auto_accept_quit = false
	_pause.beenden_gewaehlt.connect(beenden)
	_fenster_anpassen()
	_blende.color = Color.BLACK
	_wechseln(start, Color.BLACK, 0.0, 2.5)


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("vollbild"):
		var voll := DisplayServer.window_get_mode() == DisplayServer.WINDOW_MODE_FULLSCREEN
		DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED if voll else DisplayServer.WINDOW_MODE_FULLSCREEN)
		if voll:
			_fenster_anpassen()
	elif event.is_action_pressed("pause") and not _wechselt:
		_pause.oeffnen()
	elif OS.is_debug_build() and event is InputEventKey and event.is_pressed() and not event.is_echo():
		var nummer := (event as InputEventKey).physical_keycode - KEY_1
		if nummer >= 0 and nummer < SZENEN.size():
			_testsprung(nummer)


func _notification(was: int) -> void:
	if was == NOTIFICATION_WM_CLOSE_REQUEST:
		beenden()


## Erst Ruhe, dann zu: So bleibt beim Beenden nichts offen.
func beenden() -> void:
	await Klang.still()
	get_tree().quit()


## Das Fenster startet dreifach, auf kleinen Bildschirmen entsprechend kleiner.
func _fenster_anpassen() -> void:
	if DisplayServer.get_name() == "headless":
		return
	var platz := DisplayServer.screen_get_usable_rect()
	var grund := Vector2i(480, 270)
	var stufe := clampi(mini(platz.size.x / grund.x, (platz.size.y - 30) / grund.y), 1, 3)
	DisplayServer.window_set_size(grund * stufe)
	DisplayServer.window_set_position(platz.position + (platz.size - grund * stufe) / 2)


func _testsprung(nummer: int) -> void:
	if _wechselt:
		return
	Spielstand.neu_beginnen()
	var ab_hier_frei := false
	for i in nummer:
		ab_hier_frei = ab_hier_frei or SZENEN[i]["name"] == "sturz"
	if ab_hier_frei:
		Spielstand.frei = true
		Spielstand.verletzung = clampf(1.0 - 0.3 * (nummer - 3), 0.0, 1.0)
	_wechseln(SZENEN[nummer]["name"], Color.BLACK, 0.3, 0.6)


func _eintrag(szenenname: String) -> Dictionary:
	for s in SZENEN:
		if s["name"] == szenenname:
			return s
	return {}


## Wechselt mit einer Blende in der angegebenen Farbe zur nächsten Szene.
func _wechseln(szenenname: String, farbe: Color, raus: float, rein: float) -> void:
	var eintrag := _eintrag(szenenname)
	if eintrag.is_empty():
		push_error("Unbekannte Szene: " + szenenname)
		return
	_wechselt = true
	var pfad: String = eintrag["pfad"]
	if raus > 0.0:
		_blende.color = Color(farbe, _blende.color.a)
		var t := create_tween()
		t.tween_property(_blende, "color:a", 1.0, raus)
		await t.finished
	else:
		_blende.color = Color(farbe, 1.0)
	if aktuell != null:
		aktuell.queue_free()
		await aktuell.tree_exited
	var szene: PackedScene = load(pfad)
	aktuell = szene.instantiate()
	aktueller_name = szenenname
	if eintrag.has("einstieg"):
		aktuell.set("einstieg", eintrag["einstieg"])
	if aktuell.has_signal("weiter"):
		aktuell.connect("weiter", _bei_weiter)
	_buehne.add_child(aktuell)
	_wechselt = false
	var t2 := create_tween()
	t2.tween_property(_blende, "color:a", 0.0, rein)


## Gebiete und Cutscenes melden sich hier, wenn sie fertig sind.
func _bei_weiter(szenenname: String, farbe: Color, raus: float, rein: float) -> void:
	if _wechselt:
		return
	if szenenname == "beenden":
		beenden()
		return
	if szenenname == "anfang" or _eintrag(szenenname).is_empty():
		Spielstand.neu_beginnen()
		szenenname = start
	_wechseln(szenenname, farbe, raus, rein)
