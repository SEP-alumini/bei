include $(SEPINC)/SEP.top

RESDIR = Fig
DATADIR = /net/kana/marie/bei

# easily-reproducible figures
RESULTSER = rawvsp rawcmp
# non-reproducible figures
RESULTSNR =

# To link in BEI library to F77
UF77LIBS = ${BEILIBF}

grey = Grey >/dev/null title=' '

${RESDIR}/rawvsp.v:
	< ${DATADIR}/Hschlum.HH Window n3=1 f3=0 | $(grey) out=raw1.v
	< ${DATADIR}/Hschlum.HH Window n3=1 f3=1 | $(grey) out=raw2.v
	< ${DATADIR}/Hschlum.HH Window n3=1 f3=2 | $(grey) out=raw3.v
	vp_SideBySideAniso raw1.v raw2.v raw3.v >$@

${RESDIR}/rawcmp.v:
	< ${DATADIR}/cmp.HH $(grey) out=$@

# Intermediate velocity model (km/s)
intervel.H:
	Spike n1=1000 d1=0.004 n2=1 n3=1 nsp=1 title=' ' label1='time (s)' | \
	Tpow tpow=1 | Add scale=0.25 | Add add=1 >$@

#
#------------------------------------------------------------------------------
#  For cleaning up

clean: jclean
	@touch something~ @something.kmo
	@$(RM) *~ *.kmo

include $(SEPINC)/SEP.bottom
