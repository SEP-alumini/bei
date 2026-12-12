include ${SEPINC}/SEP.top
UF77LIBS = ${BEILIB}
##define CUBE2VPLOT Wiggle transp=y yreverse=1 title=" " fastplot=17
cube2vplot = Taplot pclip=100 | Ta2vplot title=" " xll=1 yll=1 xur=10 yur=10
RESULTSER = alias

default : view

${RESDIR}/alias.v: Alias.x
	Alias.x cycles=35 > junk.H
	<junk.H ${cube2vplot} > junk1.H out=${RESDIR}/alias.v

clean: jclean

include ${SEPINC}/SEP.bottom
