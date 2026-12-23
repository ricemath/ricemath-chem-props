module replay_dispatch
  use, intrinsic :: iso_c_binding
  use ricemath_chemprops
  implicit none
  private
  public :: dispatch
contains
  subroutine dispatch(is32, num, a, na, out, nout, status, field)
    logical, intent(in) :: is32
    integer, intent(in) :: num, na
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(out) :: out(:)
    integer, intent(out) :: nout
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout) :: field
    real(c_float) :: o32
    real(c_double) :: o64
    type(rm_record) :: rec
    character(len=:), allocatable :: txt
    integer :: i, nc
    out = 0
    nout = 1
    field = ''
    status = -1
    o32 = 0
    o64 = 0
    nc = 0
    i = 0
    txt = ''
    select case (num)
    case (1)
      if (.not. is32) then
        call cg_tc(a(1), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call cg_tc_f32(real(a(1), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (2)
      if (.not. is32) then
        call cg_pc(a(1), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call cg_pc_f32(real(a(1), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (3)
      if (.not. is32) then
        call cg_vc(a(1), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call cg_vc_f32(real(a(1), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (4)
      if (.not. is32) then
        call cg_tb(a(1), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call cg_tb_f32(real(a(1), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (5)
      if (.not. is32) then
        call cg_tm(a(1), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call cg_tm_f32(real(a(1), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (6)
      if (.not. is32) then
        call cg_omega(a(1), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call cg_omega_f32(real(a(1), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (7)
      if (.not. is32) then
        call rackett_volume(a(1), a(2), a(3), a(4), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call rackett_volume_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), real(a(4), c_float), &
      & o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (8)
      if (.not. is32) then
        call rackett_volume_ref(a(1), a(2), a(3), a(4), a(5), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call rackett_volume_ref_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), real(a(4), &
      & c_float), real(a(5), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (9)
      if (.not. is32) then
        call costald_volume(a(1), a(2), a(3), a(4), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call costald_volume_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), real(a(4), c_float), &
      & o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (10)
      if (.not. is32) then
        call dippr_100(a(1:5), a(6), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call dippr_100_f32(real(a(1:5), c_float), real(a(6), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (11)
      if (.not. is32) then
        call dippr_101(a(1:5), a(6), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call dippr_101_f32(real(a(1:5), c_float), real(a(6), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (12)
      if (.not. is32) then
        call dippr_102(a(1:4), a(5), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call dippr_102_f32(real(a(1:4), c_float), real(a(5), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (13)
      if (.not. is32) then
        call dippr_104(a(1:5), a(6), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call dippr_104_f32(real(a(1:5), c_float), real(a(6), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (14)
      if (.not. is32) then
        call dippr_105(a(1:4), a(5), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call dippr_105_f32(real(a(1:4), c_float), real(a(5), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (15)
      if (.not. is32) then
        call dippr_106(a(1:5), a(6), a(7), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call dippr_106_f32(real(a(1:5), c_float), real(a(6), c_float), real(a(7), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (16)
      if (.not. is32) then
        call dippr_107(a(1:5), a(6), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call dippr_107_f32(real(a(1:5), c_float), real(a(6), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (17)
      if (.not. is32) then
        nc = nint(a(1))
        call group_sum(a(2:nc + 1), a(nc + 2:na), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        nc = nint(a(1))
        call group_sum_f32(real(a(2:nc + 1), c_float), real(a(nc + 2:na), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (18)
      if (.not. is32) then
        call joback_tb(a(1), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call joback_tb_f32(real(a(1), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (19)
      if (.not. is32) then
        call joback_tm(a(1), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call joback_tm_f32(real(a(1), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (20)
      if (.not. is32) then
        call joback_tc(a(1), a(2), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call joback_tc_f32(real(a(1), c_float), real(a(2), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (21)
      if (.not. is32) then
        call joback_pc(a(1), a(2), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call joback_pc_f32(real(a(1), c_float), real(a(2), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (22)
      if (.not. is32) then
        call joback_vc(a(1), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call joback_vc_f32(real(a(1), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (23)
      if (.not. is32) then
        call joback_hf(a(1), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call joback_hf_f32(real(a(1), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (24)
      if (.not. is32) then
        call joback_gf(a(1), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call joback_gf_f32(real(a(1), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (25)
      if (.not. is32) then
        call joback_hvap(a(1), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call joback_hvap_f32(real(a(1), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (26)
      if (.not. is32) then
        call joback_hfus(a(1), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call joback_hfus_f32(real(a(1), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (27)
      if (.not. is32) then
        call joback_cp(a(1:4), a(5), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call joback_cp_f32(real(a(1:4), c_float), real(a(5), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (28)
      if (.not. is32) then
        call joback_viscosity(a(1), a(2:3), a(4), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call joback_viscosity_f32(real(a(1), c_float), real(a(2:3), c_float), real(a(4), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (29)
      if (.not. is32) then
        call lydersen_tc(a(1), a(2), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call lydersen_tc_f32(real(a(1), c_float), real(a(2), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (30)
      if (.not. is32) then
        call lydersen_pc(a(1), a(2), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call lydersen_pc_f32(real(a(1), c_float), real(a(2), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (31)
      if (.not. is32) then
        call lydersen_vc(a(1), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call lydersen_vc_f32(real(a(1), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (32)
      if (.not. is32) then
        call nasa7_cp_r(a(1:7), a(8), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call nasa7_cp_r_f32(real(a(1:7), c_float), real(a(8), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (33)
      if (.not. is32) then
        call nasa7_h_rt(a(1:7), a(8), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call nasa7_h_rt_f32(real(a(1:7), c_float), real(a(8), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (34)
      if (.not. is32) then
        call nasa7_s_r(a(1:7), a(8), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call nasa7_s_r_f32(real(a(1:7), c_float), real(a(8), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (35)
      if (.not. is32) then
        call nasa9_cp_r(a(1:9), a(10), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call nasa9_cp_r_f32(real(a(1:9), c_float), real(a(10), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (36)
      if (.not. is32) then
        call nasa9_h_rt(a(1:9), a(10), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call nasa9_h_rt_f32(real(a(1:9), c_float), real(a(10), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (37)
      if (.not. is32) then
        call nasa9_s_r(a(1:9), a(10), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call nasa9_s_r_f32(real(a(1:9), c_float), real(a(10), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (38)
      if (.not. is32) then
        call shomate_cp(a(1:8), a(9), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call shomate_cp_f32(real(a(1:8), c_float), real(a(9), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (39)
      if (.not. is32) then
        call shomate_enthalpy(a(1:8), a(9), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call shomate_enthalpy_f32(real(a(1:8), c_float), real(a(9), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (40)
      if (.not. is32) then
        call shomate_entropy(a(1:8), a(9), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call shomate_entropy_f32(real(a(1:8), c_float), real(a(9), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (41)
      if (.not. is32) then
        call letsou_stiel_viscosity(a(1), a(2), a(3), a(4), a(5), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call letsou_stiel_viscosity_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), real(a(4), &
      & c_float), real(a(5), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (42)
      if (.not. is32) then
        call chapman_enskog_viscosity(a(1), a(2), a(3), a(4), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call chapman_enskog_viscosity_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), real(a(4), &
      & c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (43)
      if (.not. is32) then
        call sato_riedel_conductivity(a(1), a(2), a(3), a(4), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call sato_riedel_conductivity_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), real(a(4), &
      & c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (44)
      if (.not. is32) then
        call eucken_conductivity(a(1), a(2), a(3), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call eucken_conductivity_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (45)
      if (.not. is32) then
        call eucken_modified_conductivity(a(1), a(2), a(3), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call eucken_modified_conductivity_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), o32, &
      & status, field)
        out(1) = real(o32, c_double)
      end if
    case (46)
      if (.not. is32) then
        call antoine_pressure(a(1), a(2), a(3), a(4), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call antoine_pressure_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), real(a(4), c_float), &
      & o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (47)
      if (.not. is32) then
        call antoine_temperature(a(1), a(2), a(3), a(4), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call antoine_temperature_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), real(a(4), &
      & c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (48)
      if (.not. is32) then
        call wagner_pressure(a(1:4), a(5), a(6), a(7), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call wagner_pressure_f32(real(a(1:4), c_float), real(a(5), c_float), real(a(6), c_float), real(a(7), c_float), &
      & o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (49)
      if (.not. is32) then
        call wagner36_pressure(a(1:4), a(5), a(6), a(7), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call wagner36_pressure_f32(real(a(1:4), c_float), real(a(5), c_float), real(a(6), c_float), real(a(7), &
      & c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (50)
      if (.not. is32) then
        call lee_kesler_pressure(a(1), a(2), a(3), a(4), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call lee_kesler_pressure_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), real(a(4), &
      & c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (51)
      if (.not. is32) then
        call ambrose_walton_pressure(a(1), a(2), a(3), a(4), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call ambrose_walton_pressure_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), real(a(4), &
      & c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (52)
      if (.not. is32) then
        call acentric_factor(a(1), a(2), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call acentric_factor_f32(real(a(1), c_float), real(a(2), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (53)
      if (.not. is32) then
        call lee_kesler_acentric(a(1), a(2), a(3), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call lee_kesler_acentric_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (54)
      if (.not. is32) then
        call watson_enthalpy(a(1), a(2), a(3), a(4), a(5), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call watson_enthalpy_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), real(a(4), c_float), &
      & real(a(5), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (55)
      if (.not. is32) then
        call pitzer_enthalpy(a(1), a(2), a(3), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call pitzer_enthalpy_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (56)
      if (.not. is32) then
        call riedel_enthalpy(a(1), a(2), a(3), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call riedel_enthalpy_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (57)
      if (.not. is32) then
        call chen_enthalpy(a(1), a(2), a(3), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        call chen_enthalpy_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case (58)
      if (.not. is32) then
        txt = repeat(' ', na)
        do i = 1, na
          txt(i:i) = achar(nint(a(i)))
        end do
        call parse_record(txt, rec, status, field)
        nout = 13
        out(1:5) = [real(rec%present, c_double), real(rec%form, c_double), real(rec%count, c_double), rec%tmin, rec%tmax]
        out(6:13) = rec%coefficients
      end if
      if (is32) then
        txt = repeat(' ', na)
        do i = 1, na
          txt(i:i) = achar(nint(a(i)))
        end do
        call parse_record_f32(txt, rec, status, field)
        nout = 13
        out(1:5) = [real(rec%present, c_double), real(rec%form, c_double), real(rec%count, c_double), rec%tmin, rec%tmax]
        out(6:13) = rec%coefficients
      end if
    case (59)
      if (.not. is32) then
        rec%present = nint(a(1))
        rec%form = nint(a(2))
        rec%count = nint(a(3))
        rec%tmin = a(4)
        rec%tmax = a(5)
        rec%coefficients = a(6:13)
        call record_eval(rec, a(14), o64, status, field)
        out(1) = real(o64, c_double)
      end if
      if (is32) then
        rec%present = nint(a(1))
        rec%form = nint(a(2))
        rec%count = nint(a(3))
        rec%tmin = a(4)
        rec%tmax = a(5)
        rec%coefficients = a(6:13)
        call record_eval_f32(rec, real(a(14), c_float), o32, status, field)
        out(1) = real(o32, c_double)
      end if
    case default
      status = -2
    end select
  end subroutine
end module replay_dispatch
