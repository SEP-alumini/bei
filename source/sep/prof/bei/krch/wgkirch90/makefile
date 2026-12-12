include ${SEPINC}/SEP.top
include ${SEPINC}/GEM90

#UF90LIBS = -lnmo -lcompops -llinops -lseplib
UF90LIBS = ${BEILIB90} -lgeef90 -lsep2df90
RESULTSER = wgkirch90

inter = ../../Inter
rasplot = Byte > junk.H; <junk.H Ta2vplot  > /dev/null
titlemig =   title="Kirchhoff migration"
titlestack = title="Stack"
data = ${inter}/agcstack.H

default: view

wgkirch.H:${data} Kirchhoff.x         ${inter}/bestslow.H
	< ${data} Kirchhoff.x slowfit=${inter}/bestslow.H halfdif=1 > wgkirch.H

${RESDIR}/wgkirch90.v ${RESDIR}/wgkirch90.v3: ${inter}/agcstack.H wgkirch.H  makefile
	<wgkirch.H           ${rasplot} out=${RESDIR}/wgkirch90.v  ${titlemig}
	<${inter}/agcstack.H ${rasplot} out=agcstack.v 	   ${titlestack}
	vp_Movie agcstack.v ${RESDIR}/wgkirch90.v >${RESDIR}/wgkirch90.v3

#Kirchhoff.o: halfdif.o
#Kirchhoff.x: halfdif.o

clean: jclean

include ${SEPINC}/SEP.bottom
