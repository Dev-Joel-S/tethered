class_name Bewegt
extends Sprite2D
## Bild, das sich ohne Pause dreht oder leicht pendelt, um seinen Ursprung.

## Drehung in Bogenmaß je Sekunde.
@export var drehung := 0.0
## Ausschlag des Pendelns in Bogenmaß, um die Lage herum, die in der Szene eingestellt ist.
@export var pendel := 0.0
## Schwingungen je Sekunde.
@export var takt := 0.3

@export_group("Ton")
@export var ton := ""
## Nach so viel Drehung klingt er wieder.
@export var ton_alle := 1.05
@export var ton_db := -26.0
@export var reichweite := 170.0

var _zeit := 0.0
var _mitte := 0.0
var _seit_ton := 0.0


func _ready() -> void:
	_mitte = rotation
	_zeit = randf() * 10.0


func _process(delta: float) -> void:
	_zeit += delta
	if drehung != 0.0:
		rotation = fposmod(rotation + drehung * delta, TAU)
		_seit_ton += absf(drehung) * delta
		if not ton.is_empty() and _seit_ton >= ton_alle:
			_seit_ton = 0.0
			Klang.spiele_bei(self, ton, ton_db, reichweite, 0.05)
	else:
		rotation = _mitte + pendel * sin(TAU * takt * _zeit) * (0.7 + 0.3 * sin(_zeit * 0.61))
