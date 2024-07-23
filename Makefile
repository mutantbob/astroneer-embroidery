D=/auto/usb/embroidery/astroneer
CONVERT=$(HOME)/vendor/Embroidermodder/libembroidery-convert/libembroidery-convert

all: $D/sylva.pes $D/desolo.pes $D/atrox.pes $D/calidor.pes $D/vesania.pes $D/novus.pes $D/glacio.pes

/tmp/sylva.csv /tmp/desolo.csv:
	LD_LIBRARY_PATH=`java-config -o`/lib/server cargo run

$D/%.pes: /tmp/%.csv
	$(CONVERT) $< $@
