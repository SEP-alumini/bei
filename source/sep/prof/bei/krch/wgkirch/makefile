include ${SEPINC}/SEP.top
UF77LIBS = ${BEILIB}
RESULTSER = wgkirch

inter = ../../Inter
rasplot = Byte > junk.H; <junk.H Ta2vplot  > /dev/null
titlemig =   title="Kirchhoff migration"
titlemigold =   title="Kirchhoff migration after gain control"
titlestack = title="AGC Stack"
data = ${inter}/agcstack.H

default: view

corrected.H: ${data} simple.x
	simple.x < ${data} tpow=-2.5 >$@

wgkirch_new.H: corrected.H Kirchhoff.x ${inter}/bestslow.H
	< corrected.H Tpow tpow=1. | Kirchhoff.x slowfit=${inter}/bestslow.H halfdif=1 |Tpow tpow=1. |Agc > wgkirch_new.H

wgkirch_old.H:${data} Kirchhoff.x ${inter}/bestslow.H
	< ${data}  Kirchhoff.x slowfit=${inter}/bestslow.H halfdif=1 > wgkirch_old.H

${RESDIR}/wgkirch.v ${RESDIR}/wgkirch.v3: ${inter}/agcstack.H wgkirch_old.H makefile wgkirch_new.H
	<wgkirch_old.H           ${rasplot} out=wgkirch_old.v  ${titlemigold}
	<wgkirch_new.H           ${rasplot} out=${RESDIR}/wgkirch.v  ${titlemig}
	<${inter}/agcstack.H ${rasplot} out=agcstack.v      ${titlestack}
	vp_Movie agcstack.v wgkirch_old.v ${RESDIR}/wgkirch.v >${RESDIR}/wgkirch.v3

#wgkirch.H:${data} Kirchhoff.x ${inter}/bestslow.H
#	< ${data} Kirchhoff.x slowfit=${inter}/bestslow.H halfdif=1 > wgkirch.H
#
#${RESDIR}/wgkirch.v ${RESDIR}/wgkirch.v3: ${inter}/agcstack.H wgkirch.H  makefile
#	<wgkirch.H           ${rasplot} out=${RESDIR}/wgkirch.v  ${titlemig}
#	<${inter}/agcstack.H ${rasplot} out=agcstack.v 	   ${titlestack}
#	vp_Movie agcstack.v ${RESDIR}/wgkirch.v >${RESDIR}/wgkirch.v3

clean: jclean


include ${SEPINC}/SEP.bottom
