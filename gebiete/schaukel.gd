class_name Schaukel
extends Node2D
## Das Brett schwingt langsam aus. Im Vorbeigehen gerät es wieder in Bewegung.

@export var schwung := 0.16

var _winkel := 0.0
var _tempo := 0.0
var _vorher := 0.0

@onready var _brett: Sprite2D = $Brett
@onready var _held: Held = get_tree().get_first_node_in_group("held")


func _ready() -> void:
	_winkel = schwung
	add_to_group("schlagziel")


## Ein Schlag schleudert das Brett herum.
func umstossen(richtung: float, wucht := 1.0) -> void:
	_tempo += signf(richtung) * 5.0 * wucht
	Klang.spiele("holz_splittern", -14.0, 1.3)


func _physics_process(delta: float) -> void:
	var weg := _held.global_position.x - global_position.x
	if absf(weg) < 14.0 and absf(_held.velocity.x) > 20.0 and absf(_tempo) < 0.6:
		_tempo += signf(_held.velocity.x) * 1.1
	_tempo += -9.0 * sin(_winkel) * delta
	_tempo *= 1.0 - 0.05 * delta
	# Ein Rest Bewegung bleibt immer.
	if absf(_winkel) < 0.02 and absf(_tempo) < schwung * 2.0:
		_tempo = signf(_tempo) * schwung * 3.0
	_winkel += _tempo * delta
	_brett.rotation = snappedf(_winkel, 0.03)
	if _vorher < 0.0 and _tempo >= 0.0 and absf(weg) < 260.0:
		Klang.spiele("ast_knarren", -27.0 + 8.0 * minf(1.0, absf(_winkel) * 3.0), 2.1, 0.05)
	_vorher = _tempo
