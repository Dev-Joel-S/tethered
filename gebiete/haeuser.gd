extends Gebiet
## Verlassene Häuser. Leere Fenster, offene Türen, eine Schaukel, die nicht zur Ruhe kommt.
## Irgendwo hier taucht der Verrückte auf, jedes Mal an einer anderen Stelle.

enum Woher { TUER, VON_HINTEN, VON_VORN }

## Offene Türen, aus denen er kommen kann.
@export var tueren: Array[float] = [1358.0, 1790.0, 1967.0]
## Zwischen diesen Stellen fällt er den Helden an, wenn er vom Bildrand kommt.
@export var frueh := 760.0
@export var spaet := 1750.0

var _woher := Woher.TUER
var _tuer := 0.0
var _ausloeser := 0.0
var _verzug := 0.0
var _war_da := false
var _er: Verrueckter


func _bereit() -> void:
	_woher = [Woher.TUER, Woher.VON_HINTEN, Woher.VON_VORN].pick_random()
	if _woher == Woher.TUER:
		_tuer = tueren.pick_random()
		_ausloeser = _tuer - randf_range(50.0, 120.0)
	else:
		_ausloeser = randf_range(frueh, spaet)
		_verzug = randf_range(0.0, 2.5)


func _physics_process(delta: float) -> void:
	super(delta)
	# Am Ende der Straße lässt er von ihm ab, in die Stadt kommt er nicht mit.
	if is_instance_valid(_er) and held.global_position.x > breite - 200.0:
		_er.fliehen(true)
	if _war_da or verlassen or held.global_position.x < _ausloeser:
		return
	_verzug -= delta
	if _verzug <= 0.0:
		_war_da = true
		_auftauchen()


func _auftauchen() -> void:
	var v: Verrueckter = (load("res://figuren/verrueckter.tscn") as PackedScene).instantiate()
	v.aus_tuer = _woher == Woher.TUER
	var x := _tuer
	if _woher == Woher.VON_HINTEN:
		x = kamera.global_position.x - 268.0
	elif _woher == Woher.VON_VORN:
		x = kamera.global_position.x + 268.0
	v.position = Vector2(x, 200.0)
	$Figuren.add_child(v)
	_er = v
