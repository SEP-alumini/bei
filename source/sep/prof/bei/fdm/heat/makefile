include ${SEPINC}/SEP.top
UF77LIBS = ${BEILIB}
default: printout

printout: heatex.2tex heatim.2tex

heatex.2tex heatim.2tex: heatex.x heatim.x 
	heatex.x - > heatex.2tex
	heatim.x - > heatim.2tex
	cat heatex.2tex
	cat heatim.2tex

clean: jclean

include ${SEPINC}/SEP.bottom
