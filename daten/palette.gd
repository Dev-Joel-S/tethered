@tool
class_name Palette
extends Resource
## Farben eines Gebiets. Rot gehört dem Faden und kommt hier nicht vor.

@export var himmel_oben := Color(0.4, 0.45, 0.5)
@export var himmel_unten := Color(0.62, 0.67, 0.7)
@export var licht := Color(0.8, 0.84, 0.86)
@export var fern := Color(0.5, 0.56, 0.6)
@export var mittel := Color(0.36, 0.42, 0.46)
@export var nah := Color(0.2, 0.25, 0.29)
@export var vordergrund := Color(0.05, 0.06, 0.08)
@export var nebel := Color(0.62, 0.67, 0.7)

## Wie kräftig die Farben sind: am Anfang und am Ende des Gebiets.
@export_range(0.0, 1.2) var farbkraft_anfang := 0.2
@export_range(0.0, 1.2) var farbkraft_ende := 0.2
@export_range(0.0, 1.0) var vignette := 0.5
