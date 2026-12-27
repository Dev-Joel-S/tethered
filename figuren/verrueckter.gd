class_name Verrueckter
extends Node2D
## Trägt als einziger Mensch außer dem Helden keinen Faden. Taucht auf, schlägt auf alles ein, haut wieder ab.
## Wen und was er wann trifft, ist jedes Mal anders.

signal weg

enum Tun { KOMMT, SUCHT, RENNT, SCHLAEGT, ZUCKT, FLIEHT }

const TEMPO := 158.0
## Länger bleibt er nie.
const HOECHSTENS := 15.0

## Kommt aus einer dunklen Tür statt vom Bildrand.
var aus_tuer := false

var _tun := Tun.KOMMT
var _zeit := 0.0
var _gesamt := 0.0
var _dauer := 0.4
var _ziel: Node2D
var _richtung := 1.0
var _vor_held := 0
var _nach_held := 0
var _held_dran := false
var _versuche := 0
var _getroffen := false
var _geschlagen: Array[Node2D] = []
var _tempo := TEMPO

@onready var koerper: Koerper = $Koerper
@onready var _held: Held = get_tree().get_first_node_in_group("held")


func _ready() -> void:
	add_to_group("verrueckter")
	_vor_held = randi_range(1, 3)
	_nach_held = randi_range(0, 2)
	koerper.blattname = "verrueckter"
	_richtung = signf(_held.global_position.x - global_position.x)
	if aus_tuer:
		modulate = Color(0.0, 0.0, 0.0, 0.0)
		create_tween().tween_property(self, "modulate", Color.WHITE, 0.3)
		koerper.zeige(&"kauern")
		_dauer = randf_range(0.35, 0.9)
	else:
		_dauer = 0.05
	Klang.spiele("verrueckter_atem" if aus_tuer else "verrueckter_schrei", -5.0, randf_range(0.92, 1.1))


func _physics_process(delta: float) -> void:
	_zeit += delta
	_gesamt += delta
	if _gesamt > HOECHSTENS and _tun != Tun.FLIEHT:
		fliehen()
	match _tun:
		Tun.KOMMT, Tun.ZUCKT:
			if _tun == Tun.ZUCKT:
				koerper.zeige(&"zucken", randf_range(0.7, 1.8))
			if _zeit >= _dauer:
				_tun = Tun.SUCHT
		Tun.SUCHT:
			_suchen()
		Tun.RENNT:
			_rennen(delta)
		Tun.SCHLAEGT:
			_schlagen(delta)
		Tun.FLIEHT:
			_wegrennen(delta)
	koerper.flip_h = _richtung < 0.0


func _suchen() -> void:
	if _vor_held > 0:
		_vor_held -= 1
		_ziel = _naechstes()
	elif not _held_dran:
		_held_dran = true
		_ziel = _held
		Klang.spiele("verrueckter_schrei", -3.0, randf_range(0.9, 1.15))
	elif _nach_held > 0:
		_nach_held -= 1
		_ziel = _naechstes()
	else:
		fliehen()
		return
	if _ziel == null:
		return
	_tun = Tun.RENNT
	_zeit = 0.0
	_tempo = TEMPO * randf_range(0.8, 1.2)


## Irgendetwas in der Nähe, das er noch nicht getroffen hat.
func _naechstes() -> Node2D:
	var da: Array[Node2D] = []
	for z: Node2D in get_tree().get_nodes_in_group("schlagziel"):
		if z not in _geschlagen and absf(z.global_position.x - _held.global_position.x) < 230.0:
			da.append(z)
	if da.is_empty():
		return null
	da.sort_custom(func(a: Node2D, b: Node2D) -> bool:
		return absf(a.global_position.x - global_position.x) < absf(b.global_position.x - global_position.x))
	return da[randi() % mini(2, da.size())]


func _rennen(delta: float) -> void:
	if not is_instance_valid(_ziel):
		_tun = Tun.SUCHT
		return
	var strecke := _ziel.global_position.x - global_position.x
	if absf(strecke) < 17.0:
		_richtung = signf(strecke) if strecke != 0.0 else _richtung
		_tun = Tun.SCHLAEGT
		_zeit = 0.0
		_getroffen = false
		koerper.spiele_neu(&"treten" if randf() < 0.45 and _ziel != _held else &"schlagen")
		Klang.spiele("schwung", -7.0, 1.0, 0.15)
		return
	_schritt(signf(strecke), _tempo * delta)
	if _zeit > 5.0:
		_tun = Tun.SUCHT


func _schritt(richtung: float, weite: float) -> void:
	_richtung = richtung
	global_position.x += richtung * weite
	var von := Vector2(global_position.x, global_position.y - 60.0)
	var frage := PhysicsRayQueryParameters2D.create(von, von + Vector2(0, 160), 1)
	var treffer := get_world_2d().direct_space_state.intersect_ray(frage)
	var boden: float = (treffer["position"] as Vector2).y if not treffer.is_empty() else global_position.y
	var hoch := boden - global_position.y
	# Über Hindernisse setzt er einfach hinweg.
	global_position.y = move_toward(global_position.y, boden, weite * 1.6)
	if absf(hoch) > 5.0:
		koerper.zeige(&"sprung")
	else:
		koerper.zeige(&"rennen", _tempo / 130.0)
		if koerper.frame in [1, 5] and koerper.frame_progress < 0.2 and _zeit > 0.1:
			Klang.spiele("schritt_stein", -15.0, 1.1, 0.1)


func _schlagen(delta: float) -> void:
	# Beim Helden springt er in den Schlag hinein, sonst liefe der einfach davon.
	if _ziel == _held and not _getroffen:
		var strecke := _held.global_position.x - global_position.x
		if absf(strecke) > 12.0:
			global_position.x += signf(strecke) * minf(absf(strecke) - 12.0, 130.0 * delta)
	var trifft := 2 if koerper.animation == &"treten" else 3
	if not _getroffen and koerper.frame >= trifft:
		_getroffen = true
		_treffen()
	if not koerper.is_playing():
		_tun = Tun.ZUCKT
		_zeit = 0.0
		_dauer = randf_range(0.8, 1.5) if _ziel == _held else randf_range(0.1, 0.7)
		if randf() < 0.5:
			Klang.spiele("verrueckter_lachen" if randf() < 0.4 else "verrueckter_atem", -7.0, randf_range(0.9, 1.15))


func _treffen() -> void:
	if not is_instance_valid(_ziel):
		return
	var kamera := get_viewport().get_camera_2d() as Kamera
	if _ziel == _held:
		if absf(_held.global_position.x - global_position.x) < 30.0 and absf(_held.global_position.y - global_position.y) < 26.0:
			_held.stossen(_richtung)
			if kamera != null:
				kamera.wackeln(3.0, 0.35)
		elif _versuche < 2:
			# Daneben. Er lässt nicht gleich locker.
			_versuche += 1
			_held_dran = false
	else:
		_geschlagen.append(_ziel)
		_ziel.call("umstossen", _richtung, randf_range(0.8, 1.25))
		if kamera != null:
			kamera.wackeln(1.4, 0.2)


func fliehen(zurueck := false) -> void:
	if _tun == Tun.FLIEHT:
		return
	_tun = Tun.FLIEHT
	_zeit = 0.0
	_tempo = TEMPO * 1.25
	_richtung = 1.0 if randf() < 0.5 and not zurueck else -1.0
	Klang.spiele("verrueckter_lachen", -8.0, randf_range(0.9, 1.1))


func _wegrennen(delta: float) -> void:
	_schritt(_richtung, _tempo * delta)
	var x := (get_viewport().get_canvas_transform() * global_position).x
	if x < -40.0 or x > 520.0 or _zeit > 5.0:
		weg.emit()
		queue_free()
