include ${SEPINC}/SEP.top

#UF90LIBS = -lnmo -lcompops -llinops -lseplib
UF90LIBS = ${BEILIB90}

RESULTSER = stretch90
#RESDIR = ./Fig
Data = /homes/sep/prof/bei/Data
Data = ../../Data

default: view

${RESDIR}/stretch90.v ${RESDIR}/stretch90.v3: ${Data}/wz.24.H  NmoMovie.x
	<${Data}/wz.24.H Window n1=400 n2=24 j1=2|Tpow tpow=2|Reverse which=2 > dat.H
	<     dat.H NmoMovie.x n3=7      > stretch.H
	< stretch.H Window     n3=1 f3=0 > dat.H
	< stretch.H Window     n3=1 f3=6 > nmo.H
	< dat.H Byte|Ta2vplot labelsz=12 title=" " out=dat.v > /dev/null
#	< nmo.H Byte|Ta2vplot labelsz=12 title=" " out=nmo.v > /dev/null
	< nmo.H Grey          labelsz=12 title=" " out=nmo.v > /dev/null
	vp_SideBySideAniso dat.v nmo.v > ${RESDIR}/stretch90.v
	vp_Movie           dat.v nmo.v > ${RESDIR}/stretch90.v3

clean: jclean


include ${SEPINC}/SEP.bottom
