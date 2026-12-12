# GP210
# homework 6
# TA: james rickett
# Nov 97

include $(SEPINC)/SEP.top

RESULTSER = question1 question2 question3 question4 question5 \
		question6 question7 question8
SYSCALLS = paper.edit paper.ps read print question4.start question6.start \
		question7.start question8.start
RESDIR = Fig
HTMLDIR = .

srcdir = Src
dn = >/dev/null
grey = Grey $(dn)
cp = /bin/cp

$(srcdir)/Wavemovie%.x: FORCE
	@(cd $(srcdir); ${MAKE} Wavemovie$*.x)

${RESDIR}/question%.v: $(srcdir)/Wavemovie%.x movie.p
	$(srcdir)/Wavemovie$*.x par=movie.p >junk.H	
	<junk.H Window n3=1 f3=0 | $(grey) title='Question $*' out=$@
	<junk.H $(grey) title='Question $*' out=$@3
	Rm junk.H

question%.edit: FORCE
	${EDITOR} $(srcdir)/wavemovie$*.rt

paper.edit: FORCE
	${EDITOR} paper.tex

clean: jclean
	@(cd $(srcdir);${MAKE} clean)

question4.start: FORCE
	${cp} $(srcdir)/wavemovie2.rt $(srcdir)/wavemovie4.rt 

question6.start: FORCE
	${cp} $(srcdir)/wavemovie1.rt $(srcdir)/wavemovie6.rt 

question7.start: FORCE
	${cp} $(srcdir)/wavemovie2.rt $(srcdir)/wavemovie7.rt 

question8.start: FORCE
	${cp} $(srcdir)/wavemovie5.rt $(srcdir)/wavemovie8.rt 

include $(SEPINC)/SEP.bottom


