extends Gebiet
## Das verfallene Viertel. Hier sieht er zum ersten Mal einen fremden Faden.

@onready var _kraehe: Vogel = $Figuren/Kraehe


func _bereit() -> void:
	_kraehe.aufgeflogen.connect(func() -> void: kamera.schaue_zurueck(2.4))


func _physics_process(delta: float) -> void:
	super(delta)
	if is_instance_valid(_kraehe) and not _kraehe.fliegt:
		var weg := _kraehe.global_position.x - held.global_position.x
		if weg < 260.0 and weg > 0.0:
			kamera.schaue_auf(_kraehe.global_position + Vector2(0, -74), 0.4, 1.8)
