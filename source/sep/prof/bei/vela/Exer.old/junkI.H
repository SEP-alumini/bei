

	in="vel.dat"
	n1=64		d1=0.064	o1=0
	n2=1		d2=1		o2=0
	n3=1		d3=1		o3=0
	esize=0

	label1="time (s)"
	label2="velocity (km/s)"
	title="NMO Velocity"



Dd:   bob@spur   Thu Apr 18 15:01:59 1996
		sets next: in="/scr6/bob/vel64.H@"
		input esize=0
		output esize=4
		n1=64
		n2=1
		n3=1
		line=0
#	output tag is "out" 
		data_format="xdr_float"



Interp1.x:   bob@spur   Thu Apr 18 15:02:09 1996
		sets next: in="/scr6/bob/junkI.H@"
		From par: ntrp = ntrp=8
		From either: n3 = n3=1
		n1=64
		n2=1
		n3=1
		o1=0
		d1=0.064
		o2=0
		d2=1
		o3=0
		d3=1
#	output tag is "out" 
		data_format="xdr_float"

