include ${SEPINC}/SEP.top
include ${SEPINC}/GEM90
#UF90LIBS = -llinops -lseplib
UF90LIBS = -lbeiops -lgemops -lsep2df90

RESULTSER = causint90 causintq90
default : view

labels = labels='in1:C in1:C` in1:in2:C in2:C` in2:CC in2'
labelq = labels='in1:C in1:C` in1:in2:C in2:C` in2:      '
dotargs = yreverse=1 overlap=.8 constsep=1 xdots=0 connect=0

${RESDIR}/causint90.v : Causint.x makefile
	Causint.x hello > junk.H
	<junk.H Dots ${labels} ${dotargs} > junk2.H out=$@

${RESDIR}/causintq90.v : Causint.x makefile
	Causint.x hello > junk.H
	<junk.H Dots ${labelq} ${dotargs} > junk2.H out=$@

clean: jclean

include ${SEPINC}/SEP.bottom
