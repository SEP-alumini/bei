include ${SEPINC}/SEP.top
UF77LIBS = ${BEILIB}
RESULTSER = yc02 yc20

default : view

${RESDIR}/yc%.v : ../../Data/wz.%.H            yc%.p
	<      ../../Data/wz.$*.H Window par=yc$*.p | Tpow par=yc$*.p > junk.H
	<junk.H Byte par=yc$*.p > junk1.H
	<junk1.H Ta2vplot > /dev/null  out=${RESDIR}/yc$*.v

clean: jclean

include ${SEPINC}/SEP.bottom
