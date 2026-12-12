C Output from Public domain Ratfor, version 1.0
      integer hetch,fetch,getch,tetch,infd,outfd,headfd,auxpar
      external hetch,fetch,getch,tetch,auxpar
      integer lcrpos
      integer fsbrk,loc,locore,input,output,head,idum
      external fsbrk,input,output,head
      character*1 basecore(1)
      common/falloc/basecore
      integer adj , cdptype
      integer n1 , n2 , n3 , na , nv , nt , nx
      real d1 , d2 , d3 , da , dv , dt , dx
      real o1 , o2 , o3 , a0 , v0 , t0 , x0
      call initpar()
      call doc('/home/oas/sep/prof/bei/vela/Ahead/Ahead.rs')
      call noieeeinterupt()
      idum=hetch('Gobbledegook','s','Lets get started.')
      lcrpos=1
      if(getch('adj','i',adj).eq.0)then
      adj=1
      endif
      call putch('From par: adj = adj','i',adj)
      if(hetch('CDPtype','i',cdptype).eq.0)then
      cdptype=1
      endif
      if(hetch('n3','i',n3).eq.0)then
      n3=1
      endif
      if(adj .eq. 0)then
      if(fetch('nt','i',nt).eq.0)then
      nt=500
      endif
      call putch('From either: nt = nt','i',nt)
      if(fetch('nx','i',nx).eq.0)then
      nx=24
      endif
      call putch('From either: nx = nx','i',nx)
      if(fetch('dt','r',dt).eq.0)then
      dt=0.008
      endif
      call putch('From either: dt = dt','r',dt)
      if(fetch('dx','r',dx).eq.0)then
      dx=.134
      endif
      call putch('From either: dx = dx','r',dx)
      if(fetch('t0','r',t0).eq.0)then
      t0=0.
      endif
      call putch('From either: t0 = t0','r',t0)
      if(fetch('x0','r',x0).eq.0)then
      x0=.264
      endif
      call putch('From either: x0 = x0','r',x0)
      if(hetch('n1','i',na).eq.0)then
      na=75
      endif
      if(hetch('n2','i',nv).eq.0)then
      nv=100
      endif
      if(hetch('d1','r',da).eq.0)then
      da=0.015
      endif
      if(hetch('d2','r',dv).eq.0)then
      dv=.0125
      endif
      if(hetch('o1','r',a0).eq.0)then
      a0=0.05
      endif
      if(hetch('o2','r',v0).eq.0)then
      v0=1.0
      endif
      else
      if(hetch('n1','i',nt).eq.0)then
      nt=500
      endif
      if(hetch('n2','i',nx).eq.0)then
      nx=24
      endif
      if(hetch('d1','r',dt).eq.0)then
      dt=0.008
      endif
      if(hetch('d2','r',dx).eq.0)then
      dx=.134
      endif
      if(hetch('o1','r',t0).eq.0)then
      t0=0.
      endif
      if(hetch('o2','r',x0).eq.0)then
      x0=.264
      endif
      if(fetch('na','i',na).eq.0)then
      na=75
      endif
      call putch('From either: na = na','i',na)
      if(fetch('nv','i',nv).eq.0)then
      nv=100
      endif
      call putch('From either: nv = nv','i',nv)
      if(fetch('da','r',da).eq.0)then
      da=0.015
      endif
      call putch('From either: da = da','r',da)
      if(fetch('dv','r',dv).eq.0)then
      dv=.0125
      endif
      call putch('From either: dv = dv','r',dv)
      if(fetch('a0','r',a0).eq.0)then
      a0=0.05
      endif
      call putch('From either: a0 = a0','r',a0)
      if(fetch('v0','r',v0).eq.0)then
      v0=1.0
      endif
      call putch('From either: v0 = v0','r',v0)
      endif
      if( adj .eq. 0)then
      call putch('label1','s','time(sec)')
      call putch('label2','s','distance(km)')
      n1 = nt
      o1 = t0
      d1 = dt
      n2 = nx
      o2 = x0
      d2 = dx
      else
      call putch('label1','s','alpha=dv/dz (1/sec)')
      call putch('label2','s','v0=velocity(km/s)')
      n1 = na
      o1 = a0
      d1= da
      n2 = nv
      o2 = v0
      d2= dv
      endif
      call putch('o1','r',o1)
      call putch('o2','r',o2)
      call putch('d1','r',d1)
      call putch('d2','r',d2)
      call putch('n1','i',n1)
      call putch('n2','i',n2)
      lmodl = lcrpos
      lcrpos = lcrpos + ((na)*(nv))*4
      lcrpos = 1 + (((lcrpos-1)+7)/8)*8
      ldata = lcrpos
      lcrpos = lcrpos + ((nt)*(nx))*4
      lcrpos = 1 + (((lcrpos-1)+7)/8)*8
      call hclose(0)
      locore=fsbrk(lcrpos-1)
      locore=loc(basecore)-locore
      call doit(adj,cdptype,n3,basecore(lmodl-locore),na,nv,da,dv,a0,v0,
     *basecore(ldata-locore),nt,nx,dt,dx,t0,x0)
      call exit(0)
      end
      subroutine doit(adj,cdptype,n3,modl,na,nv,da,dv,a0,v0,data,nt,nx,d
     *t,dx,t0,x0)
      implicit none
      integer fetch, hetch, tetch, getch, auxpar
      external fetch, hetch, tetch, getch, auxpar
      integer adj , cdptype , n3 , i3
      integer nt , nx , nv , na
      real dt , dx , dv , da
      real t0 , x0 , v0 , a0
      real modl ( na , nv ) , data ( nt , nx )
      real x0p
      do23058 i3= 1, n3 
      if( adj .eq. 0)then
      call sreed( 'in', modl, na*nv*4)
      else
      call sreed( 'in', data, nt*nx*4)
      endif
      x0p= x0 + (dx/cdptype)*((i3-1)-((i3-1)/cdptype)*cdptype)
      call ahead( adj, a0,da,v0,dv, t0,dt,x0p,dx, modl,na,nv, data,nt,nx
     * )
      if( adj .eq. 0)then
      call srite( 'out', data, nt*nx*4)
      else
      call srite( 'out', modl, na*nv*4)
      endif
23058 continue
23059 continue
      return
      end
      subroutine ahead ( adj , a0 , da , v0 , dv , t0 , dt , x0 , dx , m
     *odl , na , nv , data , nt , nx )
      implicit none
      integer fetch, hetch, tetch, getch, auxpar
      external fetch, hetch, tetch, getch, auxpar
      integer it , ix , ia , iv , adj , na , nv , nt , nx
      real a0 , da , v0 , dv , t0 , dt , x0 , dx , modl ( na , nv ) , da
     *ta ( nt , nx )
      real a , v , t , x , arccosh
      call adjnull( adj,0, modl,na*nv, data,nt*nx)
      do23064 ix= 1, nx 
      x = x0 + (ix-1) * dx
      do23066 ia= 1, na 
      a = a0 + (ia-1) * da
      do23068 iv= 1, nv 
      v = v0 + (iv-1) * dv
      t = (1/a)*arccosh(1 + (a*x)**2 / (2*v**2))
      it = 1.5 + (t - t0) / dt
      if( it .le. nt)then
      if( adj .eq. 0 )then
      data(it,ix) = data(it,ix) + modl(ia,iv) * sqrt(abs(x))
      else
      modl(ia,iv) = modl(ia,iv) + data(it,ix) * sqrt(abs(x))
      endif
      endif
23068 continue
23069 continue
23066 continue
23067 continue
23064 continue
23065 continue
      return
      end
      real function arccosh ( arg )
      implicit none
      integer fetch, hetch, tetch, getch, auxpar
      external fetch, hetch, tetch, getch, auxpar
      real arg
      arccosh = log( arg + sqrt( arg**2 - 1))
      return
      end
