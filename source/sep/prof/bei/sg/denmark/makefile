include ${SEPINC}/SEP.top
RESULTSER = denmark
default: view

DATA = ../../Data

${RESDIR}/denmark.v :  rmute.x frame.p
	<${DATA}/wz.35.H Window n1=400 j1=2 | Smooth rect1=3 >wind.H
#	<wind.H rmute.x par=frame.p  | Window f2=14 n2=20 >mute.H
	<wind.H rmute.x par=frame.p  >mute.H
	<wind.H Byte tpow=2 | Ta2vplot > junk.H out=left.v
	<mute.H Byte tpow=2 | Ta2vplot > junk.H out=rite.v
	vp_SideBySideAniso left.v rite.v > ${RESDIR}/denmark.v

clean: jclean

include ${SEPINC}/SEP.bottom
