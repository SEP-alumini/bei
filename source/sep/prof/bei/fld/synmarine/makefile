include ${SEPINC}/SEP.top
UF77LIBS = ${BEILIB}
UTUBEFLAGS = -geometry 300x400
RESULTSER = synmarine
title = title="synthetic marine data"
UVIEWFLAGS = -geometry 840x850+156+126

default : view

${RESDIR}/synmarine.v3 ${RESDIR}/synmarine.v : synmarine.x synmarine.p
	  synmarine.x  - | Smooth par=synmarine.p > junk.H
	< junk.H  Byte - > junk1.A
	< junk1.A Window n3=1 | Ta2vplot ${title}> junk1.H  out=${RESDIR}/synmarine.v
	< junk1.A               Ta2vplot ${title}> junk2.H  out=${RESDIR}/synmarine.v3

synmarine.x : synmarine.o

clean: jclean

include ${SEPINC}/SEP.bottom
