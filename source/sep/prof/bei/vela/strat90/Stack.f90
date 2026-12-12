program Stacking
  ! Stack a line given v(z) or v0+alpha*z
  !
  ! < in.H  Stack  [options] > out.H
  !
  !	2-axis is offset, 3-axis is midpoint
  !	nearest neighbor interpolation.
  !	alternate CMP types not here, see ~prof/s*n/Stack1.rs
  !
  !   Options:
  !	adj=1	is stacking, =0 is modeling
  !	nmo=0 is no weighting by using nmo0()
  !	   =1 is    weighting by using nmo1()
  !	velocity is either
  !		v0=1.5	  v(z)=v0+alpha*z
  !		alpha=0.  (use alpha=.5 for Gulf Coast.)
  !	or velocity file (actually, stacking slowness)
  !		slowfit=slowfit.H
  !	n3=1
  !%
  use sep
  use nnnmo
  use mo_mod
  use interp

  implicit none
  integer                            :: n1, n3, nx, nv, adj, nmo, n2vel
  integer                            :: i1, i2, i3, int, stat
  logical                            :: conj, slowfile
  logical, parameter                 :: pul = .true.
  real                               :: o1,d1,o2,d2, v0, alpha
  real, dimension (:),   allocatable :: stack, slow, t
  real, dimension (:,:), allocatable :: gather

  call sep_init ()
  call from_history (n1)
  call from_par ("adj", adj, 0) ; conj = (adj == 1)
  call from_history (conj, "n2", nx, 20, nv, 1)

  allocate (gather(n1,nx), stack(n1), slow(n1), t (n1))

  call from_history ("o1", o1) ; call from_history ("d1", d1)
  call from_history ("o2", o2) ; call from_history ("d2", d2)

  call from_history ("n3",n3,1)
  call from_par ("nmo", nmo, 0)
  call from_par ("int", int, 1)

  slowfile = exist_file ("slowfit")
  if (slowfile) then
     call from_aux ("slowfit","n2",n2vel)
     if (n2vel == n3) then
        call putlin('one velocity for each midpoint')
     else if (n2vel == 1) then
        call putlin('one velocity for whole line')
     else
        call erexit('velocity_n2 != data_n[23]')
     end if
  else 
     call putlin('Analytical v(z)')
     call from_par ("v0", v0, 1.5)
     call from_par ("alpha",alpha, .5)
     t = (/ (o1+(i1-1)*d1 + d1/2., i1 = 1, n1) /)
     where (alpha*t /= 0.)
        slow = 1./( v0 * sqrt( (exp(alpha*t)-1.)/(alpha*t) ))
        elsewhere
        slow = 1./ v0
     end where
  end if
  call sep_close()

  call nnnmo_init (o1, o1, d1, n1)

  if (slowfile .and. n2vel /= n3) call sep_read (slow,"slowfit")
  do i3= 1, n3     
     if (slowfile .and. n2vel == n3) call sep_read (slow,"slowfit")

     if (conj) then
        call sep_read (gather) ; stack = 0.
     else
        call sep_read (stack) ; gather = 0.
     end if

     do i2 = 1, nx
        t = slow * (o2 + d2 * (i2 - 1))
        select case (nmo)
        case (0) 
           call nnnmo_step (pul, int, lin_int, vofz_hyper_time, unit_ampl, t)
        case (1)
           call nnnmo_step (pul, int, lin_int, vofz_hyper_time, cos2D_ampl, t)
        case default
           call erexit('unknown weight option')
        end select
        stat = nnnmo_lop (conj,.true.,stack, gather (:,i2))
     end do

     if (conj) then
        call sep_write (stack)
     else
        call sep_write (gather)
     end if
  end do

  call nnnmo_close ()

  deallocate (stack, gather, slow, t)
  call exit (0)
end program Stacking

