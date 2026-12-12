include ${SEPINC}/SEP.top
UF77LIBS = ${BEILIB}
SEMINAR = yes
RESULTSER = nmo0alfa0 nmo0alfa.5 nmo1alfa.5

default: view

DOTS = Dots gaineach=0 yreverse=1 title=" " labels=Model:::::::::::Synthe-:"tic data":::::::::::Stack overlap=1.85 > junk.H

${RESDIR}/nmo0alfa%.v : Spikes.x spikes.p Boxconv.x box.p Stack.x
	Spikes.x par=spikes.p > junk.H
	cat spikes.p junk.H   > junk2.H
	<junk2.H  Boxconv.x par=box.p >junk3.H
	<junk3.H  Scale axis=1 > model.H
	< model.H Stack.x adj=0 n2=20 nmo=0 alpha=$* |Scale axis=12  > gather.H
	<gather.H Stack.x adj=1       nmo=0 alpha=$* |Scale axis=1.  > strat.H
	< model.H Scale dscale=0.            > zero.H
	Merge axis=2 space=n model.H zero.H gather.H zero.H strat.H > merge.H
	<merge.H ${DOTS} par=box.p title=alpha_$* out=${RESDIR}/nmo0alfa$*.v


${RESDIR}/nmo1alfa%.v : Spikes.x spikes.p Boxconv.x box.p Stack.x
	Spikes.x par=spikes.p > junk.H
	cat spikes.p junk.H   > junk2.H
	<junk2.H  Boxconv.x par=box.p >junk3.H
	<junk3.H  Scale axis=1 > model.H
	< model.H Stack.x adj=0 n2=20 nmo=1 alpha=$* |Scale axis=12  > gather.H
	<gather.H Stack.x adj=1       nmo=1 alpha=$* |Scale axis=1.  > strat.H
	< model.H Scale dscale=0.            > zero.H
	Merge axis=2 space=n model.H zero.H gather.H zero.H strat.H > merge.H
	<merge.H ${DOTS} par=box.p title=alpha_$* out=${RESDIR}/nmo1alfa$*.v

#STACK = Stack.o
#Stack1.x : STACK1
#
#STACK2 = Stack2.o nmo1.o
#Stack2.x : STACK2

clean: jclean

include ${SEPINC}/SEP.bottom
