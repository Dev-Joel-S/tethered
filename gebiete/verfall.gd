extends Gebiet
## Das verfallene Viertel. Alles sieht aus, als wären die Leute mitten in etwas verschwunden.
## Am Rand reißt der Nebel auf, und in der Ferne steht die Stadt.

## Zwischen diesen Stellen (x) reißt der Nebel auf und schließt sich wieder.
@export var aussicht_auf := Vector2(2470.0, 2600.0)
@export var aussicht_zu := Vector2(2780.0, 2950.0)

var _geschaut := false

@onready var _kraehe: Vogel = $Figuren/Kraehe
@onready var _lichter: Ebene = $Hintergrund/Lichter
@onready var _fern: Ebene = $Hintergrund/Fern
@onready var _mitte: Ebene = $Hintergrund/Mitte
@onready var _nebel_fern: Nebel = $Hintergrund/NebelFern
@onready var _nebel_mitte: Nebel = $Hintergrund/NebelMitte
@onready var _dichte := Vector2(_nebel_fern.dichte, _nebel_mitte.dichte)


func _bereit() -> void:
	_kraehe.aufgeflogen.connect(func() -> void: kamera.schaue_zurueck(2.4))
	_aussicht()


func _physics_process(delta: float) -> void:
	super(delta)
	if is_instance_valid(_kraehe) and not _kraehe.fliegt:
		var weg := _kraehe.global_position.x - held.global_position.x
		if weg < 260.0 and weg > 0.0:
			kamera.schaue_auf(_kraehe.global_position + Vector2(0, -34), 0.4, 1.8)
	_aussicht()


func _aussicht() -> void:
	var x := held.global_position.x
	var a := smoothstep(aussicht_auf.x, aussicht_auf.y, x) * (1.0 - smoothstep(aussicht_zu.x, aussicht_zu.y, x))
	_lichter.modulate.a = a
	_fern.modulate.a = 1.0 - 0.55 * a
	_mitte.modulate.a = 1.0 - 0.9 * a
	_nebel_fern.dichte = _dichte.x * (1.0 - 0.6 * a)
	_nebel_mitte.dichte = _dichte.y * (1.0 - 0.7 * a)
	# Einmal geht der Blick mit hinaus.
	if not _geschaut and x > aussicht_auf.y - 30.0:
		_geschaut = true
		kamera.schaue_auf(Vector2(x + 190.0, held.global_position.y - 78.0), 0.55, 2.6)
	elif _geschaut and x > aussicht_zu.x - 60.0:
		kamera.schaue_zurueck(2.2)
