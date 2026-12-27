class_name Katze
extends Node2D
## Läuft dem Helden voraus und macht ihm vor, wie es weitergeht.

signal angekommen

const TEMPO := 112.0
const SCHLEICH_TEMPO := 62.0

## Knoten mit den Wegpunkten als Kindern.
@export var weg: Node2D

var _punkte: Array[Wegpunkt] = []
var _nummer := -1
var _von := Vector2.ZERO
var _sprungzeit := 0.0
var _sprungdauer := 1.0
var _wartezeit := 0.0
var _fertig := false

@onready var koerper: Koerper = $Koerper
@onready var _held: Held = get_tree().get_first_node_in_group("held")


func _ready() -> void:
	if weg != null:
		for k in weg.get_children():
			if k is Wegpunkt:
				_punkte.append(k)
	koerper.zeige(&"sitzen")


func _physics_process(delta: float) -> void:
	if _fertig or _punkte.is_empty():
		return
	if _nummer < 0 or (_wartezeit >= 0.0 and _punkte[_nummer].warten):
		_warten(delta)
		return
	var ziel := _punkte[_nummer]
	match ziel.art:
		Wegpunkt.Art.SPRINGEN:
			_springen(delta, ziel.global_position)
		Wegpunkt.Art.SCHLEICHEN:
			_laufen(delta, ziel.global_position, SCHLEICH_TEMPO, &"schleichen")
		_:
			_laufen(delta, ziel.global_position, TEMPO, &"laufen")


func _warten(delta: float) -> void:
	_wartezeit += delta
	var abstand := absf(_held.global_position.x - global_position.x)
	var naehe := 90.0 if _nummer < 0 else _punkte[_nummer].naehe
	# Ab und zu blickt sie zurück, und das Glöckchen klingt.
	var takt := fmod(_wartezeit, 4.2)
	koerper.zeige(&"zurueckblicken" if takt > 1.4 and takt < 3.4 else &"sitzen")
	if takt - delta < 2.4 and takt >= 2.4:
		Klang.spiele("gloeckchen", -14.0, 1.0, 0.05)
	if (abstand < naehe and _wartezeit > 0.35) or (_nummer < 0 and _wartezeit > 5.0) or _held.global_position.x > global_position.x + 20.0:
		_naechster()


func _naechster() -> void:
	_nummer += 1
	_von = global_position
	_sprungzeit = 0.0
	_wartezeit = -1.0
	if _nummer >= _punkte.size():
		_fertig = true
		koerper.zeige(&"sitzen")
		angekommen.emit()
		return
	var ziel := _punkte[_nummer].global_position
	koerper.flip_h = ziel.x < _von.x
	if _punkte[_nummer].art == Wegpunkt.Art.SPRINGEN:
		_sprungdauer = clampf(_von.distance_to(ziel) / 135.0, 0.36, 1.0)
	Klang.spiele("gloeckchen", -18.0, 1.06, 0.06)


func _erreicht() -> void:
	if _punkte[_nummer].warten:
		_wartezeit = 0.0
	else:
		_naechster()


func _laufen(delta: float, ziel: Vector2, tempo: float, bewegung: StringName) -> void:
	koerper.zeige(bewegung)
	global_position.x = move_toward(global_position.x, ziel.x, tempo * delta)
	var von := global_position + Vector2(0, -12)
	var frage := PhysicsRayQueryParameters2D.create(von, von + Vector2(0, 60), 1)
	var treffer := get_world_2d().direct_space_state.intersect_ray(frage)
	if not treffer.is_empty():
		global_position.y = (treffer["position"] as Vector2).y
	if absf(global_position.x - ziel.x) < 0.5:
		_erreicht()


func _springen(delta: float, ziel: Vector2) -> void:
	_sprungzeit += delta / _sprungdauer
	var t := minf(1.0, _sprungzeit)
	var hoch := 16.0 + absf(ziel.y - _von.y) * 0.35
	koerper.zeige(&"springen", 0.0)
	koerper.frame = 0 if t < 0.5 else 1
	global_position = _von.lerp(ziel, t) + Vector2(0, -4.0 * hoch * t * (1.0 - t))
	if t >= 1.0:
		_erreicht()
