include ${SEPINC}/SEP.top
UF77LIBS = ${BEILIB}
##define CUBE2VPLOT Wiggle transp=y yreverse=1 title=" " fastplot=17
cube2vplot = Taplot pclip=100 | Ta2vplot title=" " xll=1 yll=1 xur=10 yur=10
cube2vplot = Grey   pclip=100  title=" " 
RESULTSER = subsampvrsaa

Dots = Dots gaineach=0 dots=0 seemean=1 strings=1 constsep=1 overlap=1.2 transp=1 title=" " label1=" " connect=3


default : view

${RESDIR}/subsampvrsaa.v: Alias.x FieldArray.x makefile
	Alias.x      cycles=30  n2=500       > junk1.H
	< junk1.H FieldArray.x  nxout=20     > junk2.H
	< junk1.H Window        j2=25        > junk3.H
	< junk1.H ${cube2vplot} > junko1.H out=junk1.v
	< junk2.H ${cube2vplot} > junko2.H out=junk2.v
	< junk3.H ${cube2vplot} > junko3.H out=junk3.v
#	< junk2.H ${Dots}       > junko2.H out=junk2.v
	vp_SideBySideAniso junk1.v junk3.v junk2.v > ${RESDIR}/subsampvrsaa.v

clean: jclean

include ${SEPINC}/SEP.bottom
