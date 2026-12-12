include ${SEPINC}/SEP.top
UF77LIBS = ${VPLOTF}
UF90LIBS = ${VPLOTF90}
RESULTSER = ellipse1

default : view

${RESDIR}/ellipse1.v ${RESDIR}/ellipse1.v3: ellipse1.p ellipse.x
	ellipse.x par=ellipse1.p           out=${RESDIR}/ellipse1.v  > junk
	ellipse.x par=ellipse1.p animate=1 out=${RESDIR}/ellipse1.v3 > junk

clean: jclean

include ${SEPINC}/SEP.bottom
