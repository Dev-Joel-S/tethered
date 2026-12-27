class_name Vogel
extends Node2D
## Krähe oder Taube. Sitzt, pickt und fliegt auf, wenn der Held zu nah kommt. Der Faden fliegt mit.

signal aufgeflogen

@export var blattname := "kraehe"
@export var scheu := 62.0
@export var pickt := true
@export var spiegeln := false
@export var ruft := false
@export var flugtempo := 95.0

var fliegt := false

var _tempo := Vector2.ZERO
var _zeit := 0.0
var _bis := 2.0

@onready var koerper: Koerper = $Koerper
@onready var faden: Faden = $Faden
@onready var _held: Held = get_tree().get_first_node_in_group("held")


func _ready() -> void:
	koerper.blattname = blattname
	koerper.flip_h = spiegeln
	koerper.frame = randi() % 3
	_bis = randf_range(0.5, 3.0)
	_faden_setzen()


func _physics_process(delta: float) -> void:
	_zeit += delta
	if fliegt:
		_tempo.y = move_toward(_tempo.y, -flugtempo, 150.0 * delta)
		_tempo.x = move_toward(_tempo.x, signf(_tempo.x) * flugtempo * 1.25, 120.0 * delta)
		position += _tempo * delta
		if _zeit > 5.0:
			queue_free()
	else:
		if _zeit > _bis:
			_zeit = 0.0
			_bis = randf_range(1.4, 4.0)
			koerper.zeige(&"picken" if pickt and koerper.animation == &"sitzen" else &"sitzen")
		var weg := _held.global_position - global_position
		if absf(weg.x) < scheu and absf(weg.y) < 90.0:
			auffliegen(-signf(weg.x))
	_faden_setzen()


func auffliegen(richtung: float) -> void:
	if fliegt:
		return
	fliegt = true
	_zeit = 0.0
	if richtung == 0.0:
		richtung = 1.0
	_tempo = Vector2(richtung * 30.0, -46.0)
	koerper.flip_h = richtung < 0.0
	koerper.zeige(&"fliegen")
	Klang.spiele("fluegel", -7.0, 1.0 if blattname == "kraehe" else 1.4, 0.1)
	if ruft:
		Klang.spiele("kraehe", -9.0, 1.0, 0.06)
	aufgeflogen.emit()


func _faden_setzen() -> void:
	faden.position = koerper.position + koerper.kopf()
