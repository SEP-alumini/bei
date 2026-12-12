! Kirchhoff -- Kirchhoff modeling and migration
!
! <in.H  Kirchhoff  adj=1 v0=1.5 n3=1 > out.H
!
!	adj=1	    	migration, i.e. data processing.
!
!	v0=1.5		velocity at surface.
!	
! keyword Kirchhoff
! JFC
!%
program Kirchhoff
  use sep
  use kirchfast
  use kirchtri

  implicit none
  integer                            :: n1, n2, n3, adj, pul, aal, i3, stat
  logical                            :: conj
  real, dimension (:,:), allocatable :: data, modl
  real                               :: v0, o1, o2, d1, d2, anti

  call sep_init ()
  call from_history (n1, n2)
  call from_history ("n3", n3, 1)

  call from_par ("adj", adj, 1) ; conj = (adj == 1)
  call from_par ("pul", pul, 1)
  call from_par ("aal", aal, 0)
  call from_par ("anti", anti, 1.)
 
  call from_history ("o1", o1) ; call from_history ("d1", d1)
  call from_history ("o2", o2) ; call from_history ("d2", d2)

  call from_par ("v0", v0, 1.5)
  call sep_close ()

  allocate (data(n1,n2), modl(n1,n2))

  select case (aal)
  case (0:1)
     call kirchfast_init (pul == 1, aal+1, d2, n2, o1, d1, n1, v0/2.)
  case default
     call kirchtri_init  (pul == 1, v0/2., d2, n2, o1, d1, n1, anti)
  end select

  do i3= 1, n3       ! Loop over offsets?
     if (conj) then
        call sep_read (data) ; modl = 0.
     else
        call sep_read (modl) ; data = 0.
     end if

     select case (aal)
     case (0:1)
        call kirchfast_lop2 (conj, modl, data)
     case default
        call kirchtri_lop2 (conj, modl, data)
     end select

     if (conj) then
        call sep_write (modl) 
     else
        call sep_write (data) 
     end if
  end do

  select case (aal)
  case (0:1)
     call kirchfast_close ()
  case default
     call kirchtri_close  ()
  end select

  deallocate (modl, data)
  call exit (0)
end program Kirchhoff

