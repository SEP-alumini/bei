include ${SEPINC}/SEP.top

#RATF90 = no

UF77LIBS = ${BEILIB}
ta2vplot =  Ta2vplot title=" " crowd=.82 > /dev/null

RESULTSER = yalei1 yalei2

default : view

${RESDIR}/yalei2.v : Cos.x 
	Spike par=yalei1.p n2=100 nsp=0 > zero.H
	Wavelet par=yalei1.p wavelet=ricker2 tdelay=0.15 > wvlt0.H
	Wavelet par=yalei1.p wavelet=ricker2 tdelay=0.35 > wvlt1.H
	Wavelet par=yalei1.p wavelet=ricker2 tdelay=0.55 > wvlt2.H
	Wavelet par=yalei1.p wavelet=ricker2 tdelay=0.75 > wvlt3.H
	Wavelet par=yalei1.p wavelet=ricker2 tdelay=0.95 > wvlt4.H
	Add scale=-1,1,-1,1,-1 wvlt0.H wvlt1.H wvlt2.H wvlt3.H wvlt4.H > wvlt.H
	Merge axis=2 space=n zero.H wvlt.H zero.H > junk0.H
	<     junk0.H Cos.x velocity=2.0 adj=1 h=0.0 >  junk.H
	<      junk.H Cos.x velocity=2.0 adj=0 h=0.25 > junk2.H
	<junk2.H Byte clip=70 | ${ta2vplot} title="Data (h=0.25 km)" out=junk1.v
	<junk0.H Smooth rect1=3 rect2=5 | Byte clip=0.1 |${ta2vplot} title="Data (h=0.0 km)" out=junk2.v
	<junk.H Byte clip=1 | ${ta2vplot} title="Image" out=junk3.v
	vp_SideBySideAniso junk1.v junk2.v junk3.v > junk.v
	<junk.v  vppen vpstyle=n txscale=1.9 > ${RESDIR}/yalei2.v

${RESDIR}/yalei1.v : Cos.x 
	Spike par=yalei1.p n2=100 nsp=0 > zero.H
	Wavelet par=yalei1.p wavelet=ricker2 tdelay=0.20 > wvlt0.H
	Wavelet par=yalei1.p wavelet=ricker2 tdelay=0.40 > wvlt1.H
	Wavelet par=yalei1.p wavelet=ricker2 tdelay=0.60 > wvlt2.H
	Wavelet par=yalei1.p wavelet=ricker2 tdelay=0.80 > wvlt3.H
	Wavelet par=yalei1.p wavelet=ricker2 tdelay=1.00 > wvlt4.H
	Add scale=-1,1,-1,1 wvlt1.H wvlt2.H wvlt3.H wvlt4.H > wvlt.H
	Merge axis=2 space=n zero.H wvlt.H zero.H > junk0.H
	<     junk0.H Cos.x velocity=2.0 adj=1 h=0.25 >  junk.H
	<      junk.H Cos.x velocity=2.0 adj=0 h=0 > junk2.H
	<junk0.H Smooth rect1=3 rect2=5 | Byte clip=0.1|${ta2vplot} title="Data (h=0.25 km)" out=junk1.v
	<junk2.H Byte clip=70|${ta2vplot} title="Data (h=0 km)" out=junk2.v
	<junk.H Byte clip=1|${ta2vplot} title="Image" out=junk3.v
	vp_SideBySideAniso junk1.v junk2.v junk3.v > junk.v
	<junk.v  vppen vpstyle=n txscale=1.9 > ${RESDIR}/yalei1.v

clean: jclean

include ${SEPINC}/SEP.bottom
