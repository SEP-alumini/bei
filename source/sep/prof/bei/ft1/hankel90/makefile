include ${SEPINC}/SEP.top
include ${SEPINC}/GEM90

#UF90LIBS = -lnmo -lcompops -llinops -lseplib
#UF90LIBS = -lbeiops -lgemops -lsep2df90
UF90LIBS = ${BEILIB90} -lgeef90 -lsep2df90
RESULTSER = hankel90

default: view

${RESDIR}/hankel90.v: Halfdif.x
	Spike k1=8 n1=32| Halfdif.x| Dots title=" " label1=" " >junk.H out=${RESDIR}/hankel90.v

clean: jclean

include ${SEPINC}/SEP.bottom
