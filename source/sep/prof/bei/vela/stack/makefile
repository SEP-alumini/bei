include ${SEPINC}/SEP.top
UF77LIBS = ${BEILIB}
RESULTSER = stack

default: view

dotargs = gaineach=0 yreverse=1 title=" " labels=Model:::::::::::Synthe-:"tic data":::::::::::Stack overlap=1.85
${RESDIR}/stack.v : box.p Boxconv.x Carlos.x
	Spike  par=box.p | Boxconv.x par=box.p |  Scale dscale=1. > model.H
	< model.H Carlos.x adj=0 n2=20                          > gather.H
	<gather.H Carlos.x adj=1| Scale dscale=1.|Scale dscale=3.> stack.H
	< model.H Scale dscale=0.            > zero.H
	Merge axis=2 space=n model.H zero.H gather.H zero.H stack.H > merge.H
	<merge.H Dots par=box.p ${dotargs} > junk.H out=${RESDIR}/stack.v

clean: jclean


include ${SEPINC}/SEP.bottom
