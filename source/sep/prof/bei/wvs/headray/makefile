include ${SEPINC}/SEP.top
UF77LIBS = ${VPLOTF} ${BEILIB}
UF90LIBS = ${VPLOTF90} ${BEILIB}
RESULTSER = headray

default : view

${RESDIR}/headray.v : headray.x
	headray.x - > junk.V out=${RESDIR}/headray.v

clean: jclean


include ${SEPINC}/SEP.bottom
