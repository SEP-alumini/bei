include ${SEPINC}/SEP.top
UF77LIBS = ${BEILIB}
RESULTSER = causint quiz
RESULTSNR = helgerud
default : view

labels = labels='in1:C in1:C` in1:in2:C in2:C` in2:CC in2'
labelq = labels='in1:C in1:C` in1:in2:C in2:C` in2:      '
dotargs = yreverse=1 overlap=.8 constsep=1 xdots=0 connect=0

${RESDIR}/causint.v : Causint.x makefile
	Causint.x hello > junk.H
	<junk.H Dots ${labels} ${dotargs} > junk2.H out=${RESDIR}/causint.v

${RESDIR}/quiz.v : Causint.x makefile
	Causint.x hello > junk.H
	<junk.H Dots ${labelq} ${dotargs} > junk2.H out=${RESDIR}/quiz.v

clean: jclean

include ${SEPINC}/SEP.bottom
