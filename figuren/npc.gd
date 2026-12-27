class_name Npc
extends Node2D
## Bewohner der Stadt. Geht einer Beschäftigung nach oder seines Wegs, grüßt oder spricht.
## Bevor er etwas anderes tut, strafft sich kurz der Faden.

@export var blattname := "junger_mann"
@export var spiegeln := false

@export_group("Beschäftigung")
## Bewegungen, zwischen denen die Figur wechselt.
@export var bewegungen: Array[StringName] = [&"stehen"]
@export var wechsel_min := 3.0
@export var wechsel_max := 7.0

@export_group("Weg")
## Läuft zwischen diesen beiden Stellen hin und her (Weltkoordinaten). Gleich: bleibt stehen.
@export var weg_von := 0.0
@export var weg_bis := 0.0
@export var tempo := 30.0
@export var pause_am_ende := 3.0

@export_group("Gespräch")
## Name der Datei in daten/dialoge/ ohne Endung. Leer: sagt nichts.
@export var gespraech := ""
@export var ansprechweite := 64.0

## Gemeinsamer Schritt aller Passanten, wenn im_takt() aufgerufen wurde.
const TAKT_TEMPO := 34.0
const TAKT_BILDER := 8.5

@export_group("Faden")
@export var faden_laenge := 230.0

var gesprochen := false

var _nummer := 0
var _zeit := 0.0
var _bis := 0.0
var _richtung := 1.0
var _spannung := 0.73
var _im_gespraech := false
var _redet := false
var _straff := 0.0
var _ruck := 0.0
var _still := 0.0
var _takt := 0.0
var _abgewandt := false
var _weicht := 0.0

@onready var koerper: Koerper = $Koerper
@onready var faden: Faden = $Faden
@onready var _held: Held = get_tree().get_first_node_in_group("held")


func _ready() -> void:
	koerper.blattname = blattname
	koerper.flip_h = spiegeln
	koerper.zeige(bewegungen[0])
	faden.laenge = faden_laenge
	# Fast gerade. Ganz straff wird er erst, wenn etwas an ihm zieht.
	_spannung = randf_range(0.7, 0.75)
	faden.spannung = _spannung
	_bis = randf_range(wechsel_min, wechsel_max)
	if _geht():
		_richtung = -1.0 if spiegeln else 1.0
	add_to_group("bewohner")
	Dialog.beendet.connect(_gespraech_zu_ende)
	Dialog.abgebrochen.connect(_gespraech_abgebrochen)
	_faden_setzen()


func _geht() -> bool:
	return absf(weg_bis - weg_von) > 1.0


func sprechpunkt() -> Vector2:
	return global_position + koerper.position + koerper.kopf() + Vector2(0.0, -1.0)


## Aufruf aus dem Gespräch: Mund auf, Mund zu.
func rede(an: bool) -> void:
	_redet = an


## Aufruf aus dem Gespräch: 1 zieht den Faden straff, 0 lässt ihn wieder locker.
func anspannen(staerke: float) -> void:
	_straff = staerke
	if staerke > 0.5:
		Klang.spiele("faden_dehnen", -25.0, 1.5)


## Aufruf aus dem Gespräch: geht ein paar Schritte weg vom Helden und dreht ihm den Rücken zu.
func ausweichen(weite := 24.0) -> void:
	_weicht = weite
	_abgewandt = true


## Kurzer Zug am Faden, ohne dass die Figur etwas davon merkt.
func ruck(dauer := 0.7) -> void:
	_ruck = dauer


## Hält mitten in der Bewegung inne, samt Faden.
func stillstehen(dauer: float) -> void:
	_still = dauer
	koerper.pause()
	faden.set_physics_process(false)


## Geht eine Weile im selben Schritt wie alle anderen.
func im_takt(dauer: float) -> void:
	_takt = dauer


## Ist gerade unterwegs, steht also nicht an einem Ende seines Wegs.
func unterwegs() -> bool:
	return _geht() and not _im_gespraech and (_zeit >= 0.0 or _takt > 0.0)


## Bild des Gehzyklus, das jetzt für alle gilt.
static func taktbild() -> int:
	return int(Engine.get_physics_frames() * TAKT_BILDER / Engine.physics_ticks_per_second) % 8


func _physics_process(delta: float) -> void:
	if _still > 0.0:
		_still -= delta
		if _still <= 0.0:
			koerper.play()
			faden.set_physics_process(true)
		return
	_takt = maxf(0.0, _takt - delta)
	_ruck = maxf(0.0, _ruck - delta)
	if _im_gespraech:
		_sprechen(delta)
	elif not gespraech.is_empty() and not gesprochen and _nah() and Dialog.beginne(gespraech, self):
		gesprochen = true
		_im_gespraech = true
	elif _geht():
		_gehen(delta)
	else:
		_beschaeftigen(delta)
	var soll := maxf(_spannung, 0.95 if _ruck > 0.0 else _straff)
	faden.spannung = move_toward(faden.spannung, soll, delta * (3.2 if soll > faden.spannung else 0.9))
	_faden_setzen()


func _nah() -> bool:
	return absf(_held.global_position.x - global_position.x) < ansprechweite and _held.is_on_floor()


func _sprechen(delta: float) -> void:
	var weg := _held.global_position.x - global_position.x
	if _abgewandt and not Dialog.pausiert:
		if _weicht > 0.0:
			var schritt := minf(_weicht, 26.0 * delta)
			_weicht -= schritt
			koerper.flip_h = weg > 0.0
			koerper.zeige(&"laufen", 0.8)
			global_position.x -= signf(weg) * schritt
			_auf_den_boden()
		else:
			koerper.zeige(&"reden" if _redet else &"stehen")
		return
	if absf(weg) > 6.0 and not Dialog.pausiert:
		koerper.flip_h = weg < 0.0
	if Dialog.pausiert:
		koerper.zeige(bewegungen[0])
	else:
		koerper.zeige(&"reden" if _redet else &"stehen")


## Mitten im Gespräch kam etwas dazwischen: Beim nächsten Mal fängt es neu an.
func _gespraech_abgebrochen(welches: String) -> void:
	if _im_gespraech:
		gesprochen = false
		_gespraech_zu_ende(welches)


func _gespraech_zu_ende(_welches: String) -> void:
	if not _im_gespraech:
		return
	_im_gespraech = false
	_weicht = 0.0
	_zeit = -0.8
	if not _geht() and not _abgewandt:
		koerper.flip_h = spiegeln
	koerper.zeige(&"stehen")


func _beschaeftigen(delta: float) -> void:
	_zeit += delta
	if bewegungen.size() > 1:
		_straff = 0.85 if _zeit > _bis - 0.45 else 0.0
	if _zeit < 0.0:
		return
	if _zeit > _bis:
		_zeit = 0.0
		_bis = randf_range(wechsel_min, wechsel_max)
		_nummer = (_nummer + 1) % bewegungen.size()
	koerper.zeige(bewegungen[_nummer])


func _gehen(delta: float) -> void:
	if _takt > 0.0:
		_zeit = 0.0
	if _zeit < 0.0:
		_zeit += delta
		koerper.zeige(bewegungen[0])
		# Der Zug am Faden kommt kurz vor dem ersten Schritt.
		_straff = 0.9 if _zeit > -0.45 else 0.0
		return
	_straff = 0.0
	koerper.flip_h = _richtung < 0.0
	if _takt > 0.0:
		koerper.zeige(&"laufen", 0.0)
		koerper.frame = taktbild()
	else:
		koerper.zeige(&"laufen", tempo / 32.0)
	global_position.x += _richtung * (TAKT_TEMPO if _takt > 0.0 else tempo) * delta
	_auf_den_boden()
	if (_richtung > 0.0 and global_position.x >= maxf(weg_von, weg_bis)) or (_richtung < 0.0 and global_position.x <= minf(weg_von, weg_bis)):
		_richtung = -_richtung
		_zeit = 0.0 if _takt > 0.0 else -maxf(0.6, pause_am_ende * randf_range(0.7, 1.4))


func _auf_den_boden() -> void:
	var von := global_position + Vector2(0, -14)
	var frage := PhysicsRayQueryParameters2D.create(von, von + Vector2(0, 50), 1)
	var treffer := get_world_2d().direct_space_state.intersect_ray(frage)
	if not treffer.is_empty():
		global_position.y = (treffer["position"] as Vector2).y


func _faden_setzen() -> void:
	faden.position = koerper.position + koerper.kopf()
