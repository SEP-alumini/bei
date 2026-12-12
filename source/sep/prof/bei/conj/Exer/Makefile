### Makefile for GP210 Homework 1
###  due Monday 6 October
###
### TA James Rickett (james@sep)

# include SEP rules
include $(SEPINC)/SEP.top

# subroutine libraries to link f77 (ratfor) with
UF77LIBS = ${BEILIBF} 

# define nearby directories
RESDIR = ./Fig
HTMLDIR = .

# define figures
RESULTSER = causint
RESULTSCR = dottest editmake editpaper

labels = labels="in1:C in1:CC in1:in2:C in2:CC in2:CCC in2"
dotargs = yreverse=1 overlap=.8 constsep=1 Xdots=0 connect=0

${RESDIR}/causint.v : Causint.x
	Causint.x hello | Dots $(labels) $(dotargs) > junk2.H out=$@

causint.edit: FORCE
	${EDITOR} Causint.rs

dottest.edit: FORCE
	${EDITOR} Dottest.rs

dottest.view: FORCE Dottest.x
	Dottest.x n1=128

dottest.build: FORCE
	/bin/cp Fig.backup/dottest.ps Fig/

editmake.edit:
	${EDITOR} Makefile

editmake.build: FORCE
	/bin/cp Fig.backup/editmake.ps Fig/

editpaper.edit: FORCE
	${EDITOR} paper.tex

editpaper.view: FORCE
	${MAKE} read

editpaper.build: FORCE
	/bin/cp Fig.backup/editpaper.ps Fig/

Causint.x : causint1.o
Dottest.x : causint1.o

#  For cleaning up
clean: jclean

include $(SEPINC)/SEP.bottom
