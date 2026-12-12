C Output from Public domain Ratfor, version 1.0
      integer hetch,fetch,getch,tetch,infd,outfd,headfd,auxpar
      external hetch,fetch,getch,tetch,auxpar
      integer lcrpos
      integer fsbrk,input,output,head,idum
      external fsbrk,input,output,head
      integer*8 loc, locore
      character*1 basecore(1)
      common/falloc/basecore
      integer n1 , nx , nv , adj , conj
      call initpar()
      call doc("/home/kana/sep/prof/bei/vela/strat/Stack.rs")
      call noieeeinterupt()
      idum=hetch('Gobbledegook','s','Lets get started.')
      lcrpos=1
      if(hetch('n1','i',n1).eq.0)then
      call erexit('need n1:n1')
      endif
      if(getch('adj','i',adj).eq.0)then
      adj=0
      endif
      call putch('From par: adj = adj','i',adj)
      conj=adj
      if(conj.eq.0)then
      if(hetch('n2','i',nv).eq.0)then
      call erexit('hetch n2:nv')
      endif
      if(tetch('n2','i',nx).eq.0)then
      nx=20
      endif
      call putch('nx = n2','i',nx)
      else
      if(hetch('n2','i',nx).eq.0)then
      call erexit('hetch n2:nx')
      endif
      if(tetch('n2','i',nv).eq.0)then
      nv=1
      endif
      call putch('nv = n2','i',nv)
      endif
      lgather = lcrpos
      lcrpos = lcrpos + ((n1)*(nx))*4
      lcrpos = 1 + (((lcrpos-1)+7)/8)*8
      lstack = lcrpos
      lcrpos = lcrpos + ((n1))*4
      lcrpos = 1 + (((lcrpos-1)+7)/8)*8
      lslow = lcrpos
      lcrpos = lcrpos + ((n1))*4
      lcrpos = 1 + (((lcrpos-1)+7)/8)*8
      locore=fsbrk(lcrpos-1)
      locore=loc(basecore)-locore
      call doit(n1,nx,basecore(lslow-locore),basecore(lgather-locore),ba
     *secore(lstack-locore))
      call exit(0)
      end
      subroutine doit(n1,nx,slow,gather,stack)
      implicit none
      integer fetch, hetch, tetch, getch, auxpar
      external fetch, hetch, tetch, getch, auxpar
      integer i1 , n1 , nx , adj , i3 , n3
      real gather ( n1 , nx ) , stack ( n1 ) , slow ( n1 ) , o1 , d1 , o
     *2 , d2
      real v0 , alpha , t
      integer isvelfile , n2vel , nmo , auxpar
      character * 80 filename
      if(hetch('o1','r',o1).eq.0)then
      call erexit('need o1:o1')
      endif
      if(hetch('d1','r',d1).eq.0)then
      call erexit('need d1:d1')
      endif
      if(hetch('o2','r',o2).eq.0)then
      call erexit('need o2:o2')
      endif
      if(hetch('d2','r',d2).eq.0)then
      call erexit('need d2:d2')
      endif
      if(hetch('n3','i',n3).eq.0)then
      n3=1
      endif
      if(getch('adj','i',adj).eq.0)then
      adj=0
      endif
      call putch('From par: adj = adj','i',adj)
      if(getch('nmo','i',nmo).eq.0)then
      nmo=0
      endif
      call putch('From par: nmo = nmo','i',nmo)
      isvelfile = getch('slowfit','s',filename)
      if( isvelfile .gt. 0 )then
      i1= auxpar('n2' ,'i', n2vel, 'slowfit')
      call putch( 'n2vel','i', n2vel)
      if( n2vel .eq. n3 )then
      call putlin('one velocity for each midpoint')
      else
      if( n2vel .eq. nx )then
      call putlin('one velocity for each offset?')
      else
      if( n2vel .eq. 1 )then
      call putlin('one velocity for whole line')
      else
      call erexit('velocity_n2 != data_n[23]')
      endif
      endif
      endif
      if( n2vel .eq. nx )then
      call erexit('I cannot do v(h).')
      endif
      else
      call putlin('Analytical v(z)')
      if(getch('v0','r',v0).eq.0)then
      v0=1.5
      endif
      call putch('From par: v0 = v0','r',v0)
      if(getch('alpha','r',alpha).eq.0)then
      alpha=.5
      endif
      call putch('From par: alpha = alpha','r',alpha)
      do23042 i1= 1, n1 
      t = o1+(i1-1)*d1 + d1/2.
      if( alpha*t .ne. 0. )then
      slow(i1) = 1./( v0 * sqrt( (exp(alpha*t)-1.)/(alpha*t) ) )
      else
      slow(i1) = 1./ v0
      endif
23042 continue
23043 continue
      endif
      call hclose()
      if( isvelfile.gt.0 .and. n2vel .ne. n3)then
      call sreed( 'slowfit', slow, 4*n1)
      endif
      do23048 i3= 1, n3 
      if( isvelfile.gt.0 .and. n2vel .eq. n3)then
      call sreed( 'slowfit', slow, 4*n1)
      endif
      if( adj .ne. 0)then
      call sreed( 'in', gather, n1*nx*4)
      else
      call sreed( 'in', stack, n1*4)
      endif
      if( nmo.eq.0)then
      call stack0( adj, 0, slow, o1,d1,o2,d2, n1,nx, stack, gather)
      else
      if( nmo.eq.1)then
      call stack1( adj, 0, slow, o1,d1,o2,d2, n1,nx, stack, gather)
      else
      call erexit('unknown weight option')
      endif
      endif
      if( adj .ne. 0)then
      call srite( 'out', stack, n1*4)
      else
      call srite( 'out', gather, n1*nx*4)
      endif
23048 continue
23049 continue
      return
      end
