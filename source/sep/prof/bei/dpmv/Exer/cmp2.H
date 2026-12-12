Input from a tty

Model.x:   nizar@oas   Thu May 30 18:30:47 1996
		sets next: in="/scr4/nizar/junkM.H@"
		From par: n1 = n1=200
		From par: n2 = n2=200
		From par: o1 = o1=0
		From par: d1 = d1=0.008
		From par: o2 = o2=0
		From par: d2 = d2=0.025
		From par: o3 = o3=0
		From par: d3 = d3=1
		n1=200
		n2=200
		n3=1
		o1=0
		d1=0.008
		o2=0
		d2=0.025
		o3=0
		d3=1
#	output tag is "out" 
		data_format="xdr_float"



Smooth:   nizar@oas   Thu May 30 18:30:48 1996
		sepstr_ready_out() : sets next in="stdin"
		From par: rect3 = rect3=1
		From par: rect1 = rect1=2
		From par: rect2 = rect2=3
		From par: tridiag = tridiag=0
		From par: scaleup = scaleup=0
		From par: diff1 = diff1=0
		From par: diff2 = diff2=0
		From par: agc = agc=0
		From par: absval = absval=0
		From par: sum3 = sum3=0
	Data smoothed with triangle().
		Data smoothed with: rect1=2
		Data smoothed with: rect2=3
		Data smoothed with: rect3=1
#	output tag is "out" 
		data_format="xdr_float"


Bandpass:   nizar@oas   Thu May 30 18:30:48 1996
		sets next: in="/scr4/nizar/model.H@"
		From either: n1 = n1=200
		From either: n2 = n2=200
		From either: n3 = n3=1
		From either: esize = esize=4
		From either: d1 = d1=0.008
		From par: flo = flo=10
		From par: fhi = fhi=30
		From par: nplo = nplo=6
		From par: nphi = nphi=6
		From par: phase = phase=0
		flo=0.08
		fhi=0.24
		nplo=6
		nphi=6
		phase=0
#	output tag is "out" 
		data_format="xdr_float"

label1='time (s)'
label2='distance (km)'
title='DMO Model'


Kirch2.x:   nizar@oas   Thu May 30 18:35:18 1996
		sets next: in="/scr4/nizar/coffs2.H@"
		From par: conj = conj=0
		From par: v0 = v0=1.5
		From par: tv0 = tv0=0
		From par: a = a=2
		From par: b = b=1
		From either: nh = n3=24
		From either: h0 = o3=0.1
		From either: dh = d3=0.1
		n3=24
		o3=0.1
		d3=0.1
#	output tag is "out" 
		data_format="xdr_float"



Transp23.x:   nizar@oas   Thu May 30 18:37:26 1996
		sets next: in="/scr4/nizar/cmps2.H@"
		n2=24
		o2=0.1
		d2=0.1
		n3=200
		o3=0
		d3=0.025
#	output tag is "out" 
		data_format="xdr_float"



Window:   nizar@oas   Thu May 30 18:37:29 1996
		sets next: in="/scr4/nizar/cmp2.H@"
		In:	float	Fortran (200,24,200,1)	C [1][200][24][200]
		Out:	float	Fortran (200,24,1,1)	C [1][1][24][200]
	 From History:
		 n4=1 n3=200 n2=24 n1=200 esize=4
	 From Par:
		 n1=200  #f1=0  #j1=1  #min1=0  #max1=1.592
		 n2=24  #f2=0  #j2=1  #min2=0.1  #max2=2.4
		 n3=1  #f3=100  #j3=1  #min3=2.5  #max3=2.5
		 n4=1  #f4=0  #j4=1  #min4=0  #max4=0
	 Make header useful for further processing:
		 n1=200 	 n2=24 	 n3=1 	 n4=1
		 o1=0 	 o2=0.1 	 o3=2.5 	 o4=0
		 d1=0.008 	 d2=0.1 	 d3=0.025 	 d4=1
		 label1="time (s)" 	 label2="distance (km)" 	 label3="" 	 label4=""
#	output tag is "out" 
		data_format="xdr_float"

