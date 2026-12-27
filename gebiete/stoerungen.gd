class_name Stoerungen
extends Node
## Drei kleine Aussetzer in der Stadt. Jeder kommt einmal, niemand reagiert darauf.
##
## Fenster:     Alle dunklen Fenster gehen im selben Moment an und bleiben an.
## Stillstand:  Alle halten mitten in der Bewegung inne. Tiere, Laub und der Held nicht.
## Takt:        Alle Passanten gehen eine Weile im selben Schritt.

signal passiert(welche: String)

## Zwischen diesen Stellen (x) fängt der Held die Störung ein.
@export var fenster_ab := Vector2(430.0, 560.0)
@export var stillstand_ab := Vector2(770.0, 940.0)
@export var takt_ab := Vector2(1230.0, 1330.0)
## Ab hier kommt der Takt auch, wenn gerade kaum jemand im Bild geht.
@export var takt_spaetestens := 1560.0
## Mindestabstand zwischen zwei Störungen in Sekunden.
@export var abstand := 5.0

@export var stillstand_dauer := 1.5
@export var takt_dauer := 7.0
@export var umgebungston := "stadt_schleife"

var _stellen: Dictionary = {}
var _offen: Array[String] = ["fenster", "stillstand", "takt"]
var _ruhe := 0.0
var _takt := 0.0
var _letztes_bild := -1
var _lichter: Array[Sprite2D] = []

@onready var _held: Held = get_tree().get_first_node_in_group("held")


func _ready() -> void:
	_stellen = {
		"fenster": randf_range(fenster_ab.x, fenster_ab.y),
		"stillstand": randf_range(stillstand_ab.x, stillstand_ab.y),
		"takt": randf_range(takt_ab.x, takt_ab.y),
	}
	_lichter_anlegen.call_deferred()


## Zu jedem Haus mit einem Bild "<name>_an.png" kommt eine unsichtbare Ebene mit hellen Fenstern.
func _lichter_anlegen() -> void:
	for k in get_node("../Welt").get_children():
		var haus := k as Sprite2D
		if haus == null or haus.texture == null:
			continue
		var pfad := haus.texture.resource_path.get_basename() + "_an.png"
		if not ResourceLoader.exists(pfad):
			continue
		var an := Sprite2D.new()
		an.texture = load(pfad)
		an.centered = haus.centered
		an.offset = haus.offset
		an.flip_h = haus.flip_h
		an.visible = false
		haus.add_child(an)
		_lichter.append(an)


func _physics_process(delta: float) -> void:
	_ruhe = maxf(0.0, _ruhe - delta)
	if _takt > 0.0:
		_takt -= delta
		_schritte()
	if _offen.is_empty() or _ruhe > 0.0 or (Dialog.laeuft() and not Dialog.pausiert):
		return
	var welche: String = _offen[0]
	var x := _held.global_position.x
	if x < _stellen[welche] or (welche == "takt" and x < takt_spaetestens and _gehende_im_bild() < 2):
		return
	_offen.pop_front()
	_ruhe = abstand
	ausloesen(welche)


func ausloesen(welche: String) -> void:
	match welche:
		"fenster":
			for l in _lichter:
				l.visible = true
		"stillstand":
			for b in get_tree().get_nodes_in_group("bewohner"):
				(b as Npc).stillstehen(stillstand_dauer)
			# Mit ihnen hält auch das Stimmengewirr den Atem an.
			Klang.umgebung(umgebungston, 0.12, -16.0)
			var t := create_tween()
			t.tween_interval(stillstand_dauer)
			t.tween_callback(Klang.umgebung.bind(umgebungston, 0.25, 0.0))
		"takt":
			_takt = takt_dauer
			for b in get_tree().get_nodes_in_group("bewohner"):
				(b as Npc).im_takt(takt_dauer)
	passiert.emit(welche)


func _gehende_im_bild() -> int:
	var mitte := get_viewport().get_camera_2d().global_position.x
	var anzahl := 0
	for b: Npc in get_tree().get_nodes_in_group("bewohner"):
		if b.unterwegs() and absf(b.global_position.x - mitte) < 225.0:
			anzahl += 1
	return anzahl


## Sonst hört man die Schritte der anderen nie. Jetzt fallen sie zusammen.
func _schritte() -> void:
	var bild := Npc.taktbild()
	if bild != _letztes_bild and (bild == 3 or bild == 7) and _gehende_im_bild() > 0:
		Klang.spiele("schritt_stein", -17.0, 0.9)
	_letztes_bild = bild
