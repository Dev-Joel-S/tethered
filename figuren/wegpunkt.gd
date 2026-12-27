class_name Wegpunkt
extends Marker2D
## Station auf einem Weg, zum Beispiel dem der Katze.

enum Art { LAUFEN, SPRINGEN, SCHLEICHEN }

## So kommt die Figur hierher.
@export var art := Art.LAUFEN
## Hier wartet sie, bis der Held nah genug ist.
@export var warten := false
@export var naehe := 120.0
