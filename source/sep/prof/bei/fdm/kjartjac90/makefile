include ${SEPINC}/SEP.top
UF90LIBS = ${BEILIB90}

RESULTSER = kjartjac90

default : view

tiplot = Byte | Ta2vplot label1="traveltime depth, tau" label2=horizontal title=" " xll=2 yll=2 xur=9 yur=9
${RESDIR}/kjartjac90.v: kjartjac.x
	kjartjac.x - > junk.H
	<junk.H ${tiplot} > /dev/null  out=${RESDIR}/kjartjac90.v

clean: jclean

include ${SEPINC}/SEP.bottom
