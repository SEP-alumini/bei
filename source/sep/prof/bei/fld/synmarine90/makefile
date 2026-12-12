include ${SEPINC}/SEP.top
include ${SEPINC}/GEM90

#UF90LIBS = -lseplib
UF90LIBS = -lbeiops -lgemops -lsep2df90

UTUBEFLAGS = -geometry 300x400
RESULTSER = synmarine90
title = title="synthetic marine data"

default : view

${RESDIR}/synmarine90.v3 ${RESDIR}/synmarine90.v : synmarine.x synmarine.p
	  synmarine.x  - | Smooth par=synmarine.p > junk.H
	< junk.H  Byte - > junk1.A
	< junk1.A Window n3=1 | Ta2vplot ${title}> junk1.H  out=${RESDIR}/synmarine90.v
	< junk1.A               Ta2vplot ${title}> junk2.H  out=${RESDIR}/synmarine90.v3

clean: jclean

include ${SEPINC}/SEP.bottom
