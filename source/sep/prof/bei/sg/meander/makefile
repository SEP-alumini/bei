include ${SEPINC}/SEP.top
RESULTSER = meander
DATA = ../../Data

default: view

${RESDIR}/meander.v : ${DATA}/meandercube.H
	<${DATA}/meandercube.H Byte | Ta2vplot crowd=1 fastplot=20> junk.H out=${RESDIR}/meander.v

clean: jclean

include ${SEPINC}/SEP.bottom
