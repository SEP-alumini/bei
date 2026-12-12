MAKE_DEPEND=yes
include ${SEPINC}/SEP.top
include ${SEPINC}/GEM90

#UF90LIBS = -lcompops -llinops -lseplib
#UF90LIBS = -lbeiops -lgemops -lsep2df90
UF90LIBS = ${BEILIB90} -lgeef90 -lsep2df90

UTUBEFLAGS = -geometry 220x350

plot = Byte | Ta2vplot crowd=1 crowd1=.75 fastplot=20 >/dev/null

RESULTSER = Mhi4590 Mhi45b90 Mfocus1590 Mdipplane90 Mexpandsphere90 Mzeroslope90 Mfortyfive90 Mlateralvel90 Mcompart90 Mabsorbside90

default : view

${RESDIR}/%90.v ${RESDIR}/%90.v3: %.x %.p
	 $*.x par=$*.p > $*.H
	<$*.H Window n3=1 | ${plot} out=${RESDIR}/$*90.v
	<$*.H               ${plot} out=${RESDIR}/$*90.v3



#
clean	: jclean

include ${SEPINC}/SEP.bottom

M%.x : Wavemovie.o %.o
	${F90LD} ${F90LDFLAGS} ${F90LIBDIRS} ${UF90LIBS} ${SEPLIB90F} ${SEPLIB90} ${SEPLIBF90} ${SEPLIB} ${F90LIB2} ${SYSLIB} -lsep3df -lsep3d
	${INSTALL_AOUT} 

