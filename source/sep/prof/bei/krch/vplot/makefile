include ${SEPINC}/SEP.top
UF77LIBS = ${VPLOTF}  
UF90LIBS = ${VPLOT90}  
RESULTSER = reflexpt reflkine
default : view

${RESDIR}/reflexpt.v : reflexpt.p reflector.x
	reflector.x par=reflexpt.p animate=0 out=${RESDIR}/reflexpt.v  > /dev/null
#	reflector.x par=reflexpt.p animate=1 out=${RESDIR}/reflexpt.v3 > /dev/null

${RESDIR}/reflkine.v : reflkine.p reflector.x
	reflector.x par=reflkine.p animate=0 out=${RESDIR}/reflkine.v  > /dev/null
#	reflector.x par=reflkine.p animate=1 out=${RESDIR}/reflkine.v3 > /dev/null

#${RESDIR}/tuchel.v : tuchel.p reflector.x
#	reflector.x par=tuchel.p animate=0 out=${RESDIR}/tuchel.v  > /dev/null
#	reflector.x par=tuchel.p animate=1 out=${RESDIR}/tuchel.v3 > /dev/null

clean: jclean

include ${SEPINC}/SEP.bottom
