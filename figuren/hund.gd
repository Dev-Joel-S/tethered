class_name Hund
extends Node2D
## Liegt da. Hebt den Kopf, wenn jemand vorbeikommt, und legt ihn wieder ab.

@export var naehe := 90.0
@export var spiegeln := false

var _wach := false

@onready var koerper: Koerper = $Koerper
@onready var faden: Faden = $Faden
@onready var _held: Held = get_tree().get_first_node_in_group("held")


func _ready() -> void:
	koerper.zeige(&"liegen")
	koerper.flip_h = spiegeln


func _physics_process(delta: float) -> void:
	var weg := absf(_held.global_position.x - global_position.x)
	if not _wach and weg < naehe:
		_wach = true
		koerper.spiele_neu(&"heben")
	elif _wach and weg > naehe + 40.0:
		_wach = false
		koerper.zeige(&"liegen")
	elif _wach and not koerper.is_playing():
		koerper.zeige(&"wach")
	# Kurz bevor er den Kopf hebt, strafft sich der Faden.
	faden.spannung = move_toward(faden.spannung, 0.95 if weg < naehe + 26.0 and weg > naehe - 30.0 else 0.73, delta * 1.6)
	faden.position = koerper.position + koerper.kopf()
