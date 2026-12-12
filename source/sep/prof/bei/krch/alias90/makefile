include ${SEPINC}/SEP.top
include ${SEPINC}/GEM90

UF90LIBS = -lseplib
UF90LIBS = -lbeiops -lgemops -lsep2df90

##define CUBE2VPLOT Wiggle transp=y yreverse=1 title=" " fastplot=17
cube2vplot = Taplot pclip=100 | Ta2vplot title=" " xll=1 yll=1 xur=10 yur=10
RESULTSER = alias90

default : view

${RESDIR}/alias90.v: Alias.x
	Alias.x cycles=25 > junk.H
	Alias.x cycles=35 > junk.H
	<junk.H ${cube2vplot} > junk1.H out=${RESDIR}/alias90.v

clean: jclean

include ${SEPINC}/SEP.bottom
