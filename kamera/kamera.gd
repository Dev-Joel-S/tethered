class_name Kamera
extends Camera2D
## Folgt dem Helden mit Vorausblick, bleibt in den Grenzen des Gebiets und rastet auf ganze Pixel ein.

## So weit schaut die Kamera in Laufrichtung voraus.
@export var vorausblick := 46.0
## Abstand der Bildmitte über den Füßen des Ziels.
@export var hoehe := 62.0
@export var traegheit_x := 2.6
@export var traegheit_y := 3.4
@export var grenze_links := 0.0
@export var grenze_rechts := 2000.0
@export var grenze_oben := -400.0
@export var grenze_unten := 400.0

var ziel: Node2D

var _lage := Vector2.ZERO
var _voraus := 0.0
var _boden_y := 0.0
var _fokus := Vector2.ZERO
var _fokus_staerke := 0.0
var _fokus_tween: Tween
var _wackeln := 0.0
var _wackel_dauer := 1.0


func _ready() -> void:
	process_callback = Camera2D.CAMERA2D_PROCESS_PHYSICS
	process_physics_priority = 100
	position_smoothing_enabled = false
	make_current()


## Springt sofort zum Ziel, zum Beispiel nach einem Gebietswechsel.
func springen() -> void:
	if ziel == null:
		return
	_boden_y = ziel.global_position.y
	_voraus = 0.0
	_lage = _begrenzt(Vector2(ziel.global_position.x, _boden_y - hoehe))
	_setzen(_lage)


func _physics_process(delta: float) -> void:
	if ziel == null:
		return
	var tempo := 0.0
	var am_boden := true
	if ziel is CharacterBody2D:
		tempo = clampf((ziel as CharacterBody2D).velocity.x / 60.0, -1.0, 1.0)
		am_boden = (ziel as CharacterBody2D).is_on_floor()
	_voraus = lerpf(_voraus, tempo * vorausblick, 1.0 - exp(-1.6 * delta))
	# Beim Springen bleibt das Bild ruhig, erst bei großem Höhenunterschied geht es mit.
	if am_boden or ziel.global_position.y > _boden_y or ziel.global_position.y < _boden_y - 46.0:
		_boden_y = ziel.global_position.y
	var soll := Vector2(ziel.global_position.x + _voraus, _boden_y - hoehe)
	soll = _begrenzt(soll.lerp(_fokus, _fokus_staerke))
	_lage.x = lerpf(_lage.x, soll.x, 1.0 - exp(-traegheit_x * delta))
	_lage.y = lerpf(_lage.y, soll.y, 1.0 - exp(-traegheit_y * delta))
	var aus := _lage
	if _wackeln > 0.05:
		aus += Vector2(randf_range(-1, 1), randf_range(-1, 1)) * _wackeln
		_wackeln = move_toward(_wackeln, 0.0, delta * _wackel_dauer)
	_setzen(aus)


func _setzen(punkt: Vector2) -> void:
	global_position = punkt.round()
	force_update_scroll()


func _begrenzt(p: Vector2) -> Vector2:
	var halb := get_viewport_rect().size / 2.0 / zoom
	var rechts := maxf(grenze_links + halb.x, grenze_rechts - halb.x)
	var unten := maxf(grenze_oben + halb.y, grenze_unten - halb.y)
	return Vector2(clampf(p.x, grenze_links + halb.x, rechts), clampf(p.y, grenze_oben + halb.y, unten))


## Zieht den Blick zu einem Punkt. staerke 0 bis 1.
func schaue_auf(punkt: Vector2, staerke := 0.6, dauer := 1.5) -> void:
	_fokus = punkt
	_fokus_blenden(staerke, dauer)


func schaue_zurueck(dauer := 1.5) -> void:
	_fokus_blenden(0.0, dauer)


func _fokus_blenden(staerke: float, dauer: float) -> void:
	if _fokus_tween != null:
		_fokus_tween.kill()
	_fokus_tween = create_tween().set_trans(Tween.TRANS_SINE).set_ease(Tween.EASE_IN_OUT)
	_fokus_tween.tween_property(self, "_fokus_staerke", staerke, dauer)


func wackeln(staerke: float, dauer := 0.4) -> void:
	_wackeln = staerke
	_wackel_dauer = staerke / maxf(0.05, dauer)


## Doppelt so nah, für stille Momente. Ganzzahlig, damit die Pixel sauber bleiben.
func nah(an: bool) -> void:
	zoom = Vector2(2, 2) if an else Vector2.ONE
	hoehe = 26.0 if an else 62.0
	springen()
