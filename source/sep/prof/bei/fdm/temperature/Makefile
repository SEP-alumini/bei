include ${SEPINC}/SEP.top

MATHDIR = ./mathematica
MATH = math -batchoutput >/dev/null
#RESDIR = ../Fig

RESULTSCR = temperature

${RESDIR}/%.ps: ${MATHDIR}/%.m
	<${MATHDIR}/$*.m ${MATH}
	echo "Reproducible if you have Mathematica for the Unix Shell" > ${RESDIR}/$*.warning
	echo "At SEP mathematica runs on Koko and Taal." >> ${RESDIR}/$*.warning
	${MV} junk.ps  ${RESDIR}/$*.ps

#	cat $*.s  > ${RESDIR}/$*.ps	
#	sed -e 1,2d junk.ps >>${RESDIR}/$*.ps

clean : jclean

include ${SEPINC}/SEP.bottom
