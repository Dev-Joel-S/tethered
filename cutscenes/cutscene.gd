class_name Cutscene
extends Node
## Spielt eine Folge von Einstellungen ab. Für eine neue Cutscene diese Szene erben und die Liste füllen.

signal weiter(szenenname: String, farbe: Color, raus: float, rein: float)

@export var einstellungen: Array[Einstellung] = []
@export var danach := ""
@export var schlussfarbe := Color.BLACK
@export var schluss_raus := 0.0
@export var schluss_rein := 1.0
@export_range(0.0, 1.2) var farbkraft := 0.24

var _e: Einstellung
var _zeit := 0.0
var _nummer := -1
var _ton_gespielt := false
var _gerissen := false

@onready var _bild: Sprite2D = $Leinwand/Bild
@onready var _figur: Sprite2D = $Leinwand/Figur
@onready var _faden: Faden = $Leinwand/Faden
@onready var _nah: FadenNah = $Leinwand/FadenNah
@onready var _blende: ColorRect = $Leinwand/Blende


func _ready() -> void:
	(($Nachbearbeitung/Flaeche as ColorRect).material as ShaderMaterial).set_shader_parameter("farbkraft", farbkraft)
	_naechste()


func _naechste() -> void:
	_nummer += 1
	if _nummer >= einstellungen.size():
		set_process(false)
		_vorbei()
		weiter.emit(danach, schlussfarbe, schluss_raus, schluss_rein)
		return
	_e = einstellungen[_nummer]
	_zeit = 0.0
	_ton_gespielt = _e.ton.is_empty()
	_gerissen = false
	_bild.texture = _e.bild
	_figur.texture = _e.figur
	_figur.visible = _e.figur != null
	_nah.visible = _e.faden_nah
	_nah.neu(_e.riss_bei)
	_blende.color = Color(_e.blende_farbe, 1.0 if _e.blende_dauer > 0.0 else 0.0)
	if not _e.umgebung.is_empty():
		Klang.umgebung(_e.umgebung, 0.4)
	_stellen(0.0)
	_faden.visible = _e.faden_zeigen
	_faden.dicke = _e.faden_dicke
	if _e.faden_zeigen:
		_faden.gerissen = false
		_faden.laenge = _faden.global_position.y + 60.0
		_faden.verankern(Vector2(_faden.global_position.x, -60.0))


## Zum Überschreiben: Was am Ende im Spielstand gelten soll.
func _vorbei() -> void:
	pass


func _process(delta: float) -> void:
	_zeit += delta
	if not _ton_gespielt and _zeit >= _e.ton_ab:
		_ton_gespielt = true
		Klang.spiele(_e.ton, _e.ton_db)
	if _e.riss_bei >= 0.0 and not _gerissen and _zeit >= _e.riss_bei:
		_gerissen = true
		if _e.faden_zeigen:
			_faden.reissen()
	if _e.blende_dauer > 0.0:
		_blende.color.a = clampf(1.0 - _zeit / _e.blende_dauer, 0.0, 1.0)
	_stellen(clampf(_zeit / _e.dauer, 0.0, 1.0))
	if _zeit >= _e.dauer:
		_naechste()


func _stellen(t: float) -> void:
	var weich := t
	if _e.auslaufen > 0.0:
		weich = lerpf(t, 1.0 - pow(1.0 - t, 3.0), _e.auslaufen)
	elif _e.auslaufen < 0.0:
		weich = lerpf(t, t * t, -_e.auslaufen)
	var ruck := Vector2(randf_range(-1, 1), randf_range(-1, 1)) * _e.wackeln
	_bild.position = (_e.von.lerp(_e.bis, weich) + ruck).round()
	var ort := _e.figur_von.lerp(_e.figur_bis, weich)
	var g := lerpf(_e.figur_groesse_von, _e.figur_groesse_bis, weich)
	var halb := _figur.texture.get_size() / 2.0 if _figur.texture != null else Vector2.ZERO
	_figur.position = (ort + halb + ruck).round()
	_figur.rotation = lerpf(_e.figur_drehung_von, _e.figur_drehung_bis, weich)
	_figur.scale = Vector2(g, g)
	if _e.figur != null:
		_faden.global_position = _figur.position + ((_e.faden_kopf - halb) * g).rotated(_figur.rotation)
	else:
		_faden.global_position = _bild.position + _e.faden_kopf
	_faden.sichtbarkeit = lerpf(_e.faden_sichtbar_von, _e.faden_sichtbar_bis, smoothstep(0.0, 0.8, t))
	_faden.spannung = lerpf(_e.faden_spannung_von, _e.faden_spannung_bis, t)
	_nah.spannung = clampf(_zeit / _e.riss_bei, 0.0, 1.0) if _e.riss_bei > 0.0 else t
