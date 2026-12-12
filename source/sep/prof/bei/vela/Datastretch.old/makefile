include ${SEPINC}/SEP.top
UF77LIBS = ${BEILIB}
RESULTSER = stretch

default: view

${RESDIR}/stretch.v ${RESDIR}/stretch.A : dat.v nmo.v stretch.H NmoMovie.x
	< stretch.H Byte - > ${RESDIR}/stretch.A  out=stdout
	vp_SideBySideAniso dat.v nmo.v > ${RESDIR}/stretch.v

stretch.H nmo.H dat.H: ../../Data/wz.24.H  NmoMovie.x
	<../../Data/wz.24.H Window n1=400 n2=24 j1=2|Tpow tpow=2|Reverse which=2 > dat.H
	<   dat.H NmoMovie.x n3=7      > stretch.H
	< stretch.H Window n3=1 f3=0 > dat.H
	< stretch.H Window n3=1 f3=6 > nmo.H

%.v : %.H
	< $*.H Byte | Ta2vplot labelsz=12 title=" " out=$*.v > $*.V

clean: jclean


include ${SEPINC}/SEP.bottom
