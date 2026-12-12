include ${SEPINC}/SEP.top
#raster2vplot = Ta2vplot xll=0 yll=0 xur=13.65 yur=10.24
raster2vplot = Dd esize=4 | Wiggle yreverse=y transp=y title=" "
wiggle =  Wiggle yreverse=y transp=y title=" "
data =  ../../Data/dynamics.H
RESULTSER = toldi reciptrace recipslice

default: view

${RESDIR}/toldi.v : ${data}
	<${data} Window n1=375 n2=1 f2=9 > toldi.A
	<toldi.A Dd esize=4 > junk.H
	<junk.H Grey title=" "> junk1.H out=${RESDIR}/toldi.v

#					Not the same as 1985 book
wigarg = title=" " overplot=1 qclip=99.5 zplot=.4 wantaxis2=n xll=0 xur=13 yll=.5 yur=10.
${RESDIR}/reciptrace.v : ${data} makefile
	<${data} Window f3=5 n3=1 >junk.H
	<junk.H Dd esize=4 | NMO conj=1 > cmp.H
	<cmp.H Window f2=0 n2=1  > farm.H
	<cmp.H Window f2=27 n2=1 > farp.H
	<cmp.H Window f2=5 n2=1  > midm.H
	<cmp.H Window f2=22 n2=1 > midp.H
	<cmp.H Window f2=5 n2=1  > nerm.H
	<cmp.H Window f2=22 n2=1 > nerp.H
	Merge axis=2 space=n farm.H midm.H nerm.H > top.H
	Merge axis=2 space=n farp.H midp.H nerp.H > bot.H
	Cat top.H bot.H > cat.H
	<cat.H Wiggle ${wigarg} > junk1.H out=${RESDIR}/reciptrace.v

${RESDIR}/recipslice.v : slice1.v slice2.v
	vp_OverUnderAniso slice1.v slice2.v > ${RESDIR}/recipslice.v

slice%.v : slice%.A
	<slice$*.A Dd esize=4 | Grey title=" " >slice$*.V out=slice$*.v

slice1.A :${data}
#	<${data} Window min1=1   n1=1 | Window | Transp plane=12> slice1.A
	<${data} Window min1=1   n1=1 | Window > slice1.A

slice2.A :${data}
#	<${data} Window min1=2.5   n1=1 | Window | Transp plane=12> slice2.A
	<${data} Window min1=2.5   n1=1 | Window > slice2.A

clean: jclean

include ${SEPINC}/SEP.bottom
