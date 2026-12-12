include ${SEPINC}/SEP.top

RATF90 = no

UF77LIBS = ${BEILIB}
UTUBEFLAGS = -geometry 220x350

RESULTSER = Mhi45 Mhi45b Mfocus15 Mdipplane Mexpandsphere Mzeroslope Mfortyfive Mlateralvel Mcompart Mabsorbside Mlateralvel

plot = Byte | Ta2vplot crowd=1 crowd1=.75 fastplot=20 >/dev/null

default : view


${RESDIR}/%.v ${RESDIR}/%.v3: %.x %.p
	 $*.x par=$*.p > $*.H
	<$*.H Window n3=1 | ${plot} out=${RESDIR}/$*.v
	<$*.H               ${plot} out=${RESDIR}/$*.v3

ifneq (${RATF90},yes)
M%.x : Wavemovie.o %.o
	${F77_LN}
else
M%.x : Wavemovie.o %.o
	${F9077_LN}
endif

clean	: jclean

include ${SEPINC}/SEP.bottom
