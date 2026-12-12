include ${SEPINC}/SEP.top
UCLIBS = ${VPLOTLIBC}
RESULTSER = geqs geq2s

default: view

${RESDIR}/geqs.v: sg.x
	sg.x 1. > /dev/null out=${RESDIR}/geqs.v

${RESDIR}/geq2s.v: sg.x
	sg.x 2. >/dev/null out=${RESDIR}/geq2s.v

clean: jclean

include ${SEPINC}/SEP.bottom
