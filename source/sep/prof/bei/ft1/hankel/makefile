include ${SEPINC}/SEP.top
UF77LIBS = ${VPLOTF}   ${BEILIB}
UF90LIBS = ${VPLOTF90} ${BEILIB}
RESULTSER = hyparea hyplay hankel

default: view

${RESDIR}/hyplay.v: lay.x
	lay.x
	mv junk.v  ${RESDIR}/hyplay.v

${RESDIR}/hyparea.v: hyp.x
	hyp.x 
	mv junk.v  ${RESDIR}/hyparea.v

${RESDIR}/hankel.v: Halfdif.x
	Spike k1=8 n1=32| Halfdif.x| Dots title=" " label1=" " >junk.H out=${RESDIR}/hankel.v

clean: jclean

include ${SEPINC}/SEP.bottom
