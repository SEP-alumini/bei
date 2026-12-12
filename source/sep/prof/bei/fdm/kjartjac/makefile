include ${SEPINC}/SEP.top
UF77LIBS = ${BEILIB}
RESULTSER = kjartjac

RATF90 = no

default : view

tiplot = Byte | Ta2vplot label1="traveltime depth, tau" label2=horizontal title=" " xll=2 yll=2 xur=9 yur=9
${RESDIR}/kjartjac.v: kjartjac.x
	kjartjac.x - > junk.H
	<junk.H Transp > junk1.H
	<junk1.H ${tiplot} > /dev/null  out=${RESDIR}/kjartjac.v

clean: jclean

include ${SEPINC}/SEP.bottom
