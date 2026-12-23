      *> Given the generated references, when both C precisions are called,
      *> then values agree and invalid arguments return a status.
       identification division.
       program-id. inverse-mixture.
       environment division.
       input-output section.
       file-control.
           select refs assign to dynamic file-path
               organization is line sequential
               file status is fs.
       data division.
       file section.
       fd refs.
       01 ref-line pic x(2048).
       working-storage section.
       copy RMCPDET.
       01 file-path pic x(128).
       01 fs pic xx.
       01 ws-columns.
          02 ws-column pic x(512) occurs 6.
       01 av.
          02 a usage comp-2 occurs 16.
       01 bv.
          02 b usage comp-2 occurs 16.
       01 afv.
          02 af usage comp-1 occurs 16.
       01 bfv.
          02 bf usage comp-1 occurs 16.
       01 ev.
          02 e usage comp-2 occurs 3.
       01 efv.
          02 ef usage comp-1 occurs 3.
       01 out64 usage comp-2.
       01 out32 usage comp-1.
       01 want usage comp-2.
       01 tolerance usage comp-2.
       01 rc usage binary-long.
       01 n usage binary-double unsigned.
       01 m usage binary-double unsigned.
       01 i usage binary-long.
       01 j usage binary-long.
       01 p usage binary-long.
       01 precision-kind usage binary-long.
       01 invalid-kind usage binary-long.
       01 file-kind usage binary-long.
       01 rows usage binary-long value 0.
       01 problems usage binary-long value 0.
       01 token pic x(128).
       01 end-flag pic 9.
       procedure division.
       main-para.
           perform varying file-kind from 1 by 1 until file-kind > 2
               if file-kind = 1
                   move "tests/data/inverse.tsv" to file-path
               else
                   move "tests/data/mixture.tsv" to file-path
               end-if
               open input refs
               if fs not = "00"
                   display "cannot open " function trim(file-path)
                   move 1 to return-code
                   stop run
               end-if
               move 0 to end-flag
               perform until end-flag = 1
                   read refs
                       at end move 1 to end-flag
                       not at end
                           if ref-line(1:1) not = "#"
                               perform one-row
                           end-if
                   end-read
               end-perform
               close refs
           end-perform
           if rows < 14 add 1 to problems end-if
           if problems not = 0
               display "inverse-mixture failures: " problems
               move 1 to return-code
           else
               display "inverse-mixture reference and invalid inputs pass: " rows
           end-if
           stop run.
       one-row.
           initialize ws-columns av bv ev
           unstring ref-line delimited by x"09" into
               ws-column(1) ws-column(2) ws-column(3) ws-column(4) ws-column(5) ws-column(6)
           end-unstring
           move 1 to p
           move 0 to n
           perform until p > function length(function trim(ws-column(2)))
               unstring ws-column(2) delimited by all space into token
                   with pointer p
               end-unstring
               add 1 to n
               compute a(n) = function numval-f(token)
           end-perform
           if file-kind = 1
               compute want = function numval-f(ws-column(3))
               perform varying i from 1 by 1 until i > 3
                   compute j = i + 3
                   compute e(i) = function numval-f(ws-column(j))
               end-perform
           else
               move 1 to p
               move 0 to m
               perform until p > function length(function trim(ws-column(3)))
                   unstring ws-column(3) delimited by all space into token
                       with pointer p
                   end-unstring
                   add 1 to m
                   compute b(m) = function numval-f(token)
               end-perform
               if ws-column(4) not = "-"
                   compute e(1) = function numval-f(ws-column(4))
               end-if
               compute want = function numval-f(ws-column(5))
           end-if
           perform varying precision-kind from 1 by 1 until precision-kind > 2
               perform varying i from 1 by 1 until i > 16
                   move a(i) to af(i)
                   move b(i) to bf(i)
               end-perform
               perform varying i from 1 by 1 until i > 3
                   move e(i) to ef(i)
               end-perform
               perform varying invalid-kind from 0 by 1 until invalid-kind > 1
                   if invalid-kind = 1
                       if file-kind = 1
                           move e(2) to e(3)
                           move ef(2) to ef(3)
                       else
                           move -1 to a(1) af(1)
                       end-if
                   end-if
                   move -1 to rc
                   if precision-kind = 1
                       perform call-double
                   else
                       perform call-single
                       move out32 to out64
                   end-if
                   if invalid-kind = 1
                       if rc = 0 add 1 to problems end-if
                   else
                       if file-kind = 1
                           compute tolerance = 1.0E-8 * want
                           if precision-kind = 2
                               compute tolerance = 1.0E-5 * want
                           end-if
                       else
                           compute tolerance = 4 * 2.220446049250313E-16
                               * function max(function abs(want), 1.0E-300)
                           if precision-kind = 2
                               compute tolerance = 4 * 1.1920928955078125E-7
                                   * function max(function abs(want), 1.0E-300)
                           end-if
                       end-if
                       if rc not = 0 or function abs(out64 - want) > tolerance
                           display "reference differs: " function trim(ws-column(1))
                               " precision=" precision-kind " status=" rc
                               " got=" out64 " expected=" want
                           add 1 to problems
                       end-if
                   end-if
               end-perform
               *> Restore arguments changed for the invalid call.
               move 1 to p
               perform varying i from 1 by 1 until i > n
                   unstring ws-column(2) delimited by all space into token
                       with pointer p
                   end-unstring
                   compute a(i) = function numval-f(token)
               end-perform
               if file-kind = 1 compute e(3) = function numval-f(ws-column(6)) end-if
           end-perform
           add 1 to rows.
       call-double.
           evaluate function trim(ws-column(1))
             when "wagner_temperature"
               call "rm_chemprops_wagner_temperature" using
                   by reference a(1)
                   by value a(5) a(6) e(1) e(2) e(3)
                   by reference out64 RM-DETAIL returning rc
               end-call
             when "wagner36_temperature"
               call "rm_chemprops_wagner36_temperature" using
                   by reference a(1)
                   by value a(5) a(6) e(1) e(2) e(3)
                   by reference out64 RM-DETAIL returning rc
               end-call
             when "dippr_100_temperature"
               call "rm_chemprops_dippr_100_temperature" using
                   by reference a(1)
                   by value e(1) e(2) e(3)
                   by reference out64 RM-DETAIL returning rc
               end-call
             when "dippr_101_temperature"
               call "rm_chemprops_dippr_101_temperature" using
                   by reference a(1)
                   by value e(1) e(2) e(3)
                   by reference out64 RM-DETAIL returning rc
               end-call
             when "dippr_102_temperature"
               call "rm_chemprops_dippr_102_temperature" using
                   by reference a(1)
                   by value e(1) e(2) e(3)
                   by reference out64 RM-DETAIL returning rc
               end-call
             when "dippr_104_temperature"
               call "rm_chemprops_dippr_104_temperature" using
                   by reference a(1)
                   by value e(1) e(2) e(3)
                   by reference out64 RM-DETAIL returning rc
               end-call
             when "dippr_105_temperature"
               call "rm_chemprops_dippr_105_temperature" using
                   by reference a(1)
                   by value e(1) e(2) e(3)
                   by reference out64 RM-DETAIL returning rc
               end-call
             when "dippr_106_temperature"
               call "rm_chemprops_dippr_106_temperature" using
                   by reference a(1)
                   by value a(6) e(1) e(2) e(3)
                   by reference out64 RM-DETAIL returning rc
               end-call
             when "dippr_107_temperature"
               call "rm_chemprops_dippr_107_temperature" using
                   by reference a(1)
                   by value e(1) e(2) e(3)
                   by reference out64 RM-DETAIL returning rc
               end-call
             when "kay_tc"
               call "rm_chemprops_kay_tc" using
                   by reference a(1) by value n
                   by reference b(1) by value m
                   by reference out64 RM-DETAIL returning rc
               end-call
             when "kay_pc"
               call "rm_chemprops_kay_pc" using
                   by reference a(1) by value n
                   by reference b(1) by value m
                   by reference out64 RM-DETAIL returning rc
               end-call
             when "kay_omega"
               call "rm_chemprops_kay_omega" using
                   by reference a(1) by value n
                   by reference b(1) by value m
                   by reference out64 RM-DETAIL returning rc
               end-call
             when "lorentz_sigma"
               call "rm_chemprops_lorentz_sigma" using
                   by value a(1) b(1)
                   by reference out64 RM-DETAIL returning rc
               end-call
             when "berthelot_epsilon"
               call "rm_chemprops_berthelot_epsilon" using
                   by value a(1) b(1) e(1)
                   by reference out64 RM-DETAIL returning rc
               end-call
             when other
               add 1 to problems
           end-evaluate.
       call-single.
           evaluate function trim(ws-column(1))
             when "wagner_temperature"
               call "rm_chemprops_wagner_temperature_f32" using
                   by reference af(1)
                   by value af(5) af(6) ef(1) ef(2) ef(3)
                   by reference out32 RM-DETAIL returning rc
               end-call
             when "wagner36_temperature"
               call "rm_chemprops_wagner36_temperature_f32" using
                   by reference af(1)
                   by value af(5) af(6) ef(1) ef(2) ef(3)
                   by reference out32 RM-DETAIL returning rc
               end-call
             when "dippr_100_temperature"
               call "rm_chemprops_dippr_100_temperature_f32" using
                   by reference af(1)
                   by value ef(1) ef(2) ef(3)
                   by reference out32 RM-DETAIL returning rc
               end-call
             when "dippr_101_temperature"
               call "rm_chemprops_dippr_101_temperature_f32" using
                   by reference af(1)
                   by value ef(1) ef(2) ef(3)
                   by reference out32 RM-DETAIL returning rc
               end-call
             when "dippr_102_temperature"
               call "rm_chemprops_dippr_102_temperature_f32" using
                   by reference af(1)
                   by value ef(1) ef(2) ef(3)
                   by reference out32 RM-DETAIL returning rc
               end-call
             when "dippr_104_temperature"
               call "rm_chemprops_dippr_104_temperature_f32" using
                   by reference af(1)
                   by value ef(1) ef(2) ef(3)
                   by reference out32 RM-DETAIL returning rc
               end-call
             when "dippr_105_temperature"
               call "rm_chemprops_dippr_105_temperature_f32" using
                   by reference af(1)
                   by value ef(1) ef(2) ef(3)
                   by reference out32 RM-DETAIL returning rc
               end-call
             when "dippr_106_temperature"
               call "rm_chemprops_dippr_106_temperature_f32" using
                   by reference af(1)
                   by value af(6) ef(1) ef(2) ef(3)
                   by reference out32 RM-DETAIL returning rc
               end-call
             when "dippr_107_temperature"
               call "rm_chemprops_dippr_107_temperature_f32" using
                   by reference af(1)
                   by value ef(1) ef(2) ef(3)
                   by reference out32 RM-DETAIL returning rc
               end-call
             when "kay_tc"
               call "rm_chemprops_kay_tc_f32" using
                   by reference af(1) by value n
                   by reference bf(1) by value m
                   by reference out32 RM-DETAIL returning rc
               end-call
             when "kay_pc"
               call "rm_chemprops_kay_pc_f32" using
                   by reference af(1) by value n
                   by reference bf(1) by value m
                   by reference out32 RM-DETAIL returning rc
               end-call
             when "kay_omega"
               call "rm_chemprops_kay_omega_f32" using
                   by reference af(1) by value n
                   by reference bf(1) by value m
                   by reference out32 RM-DETAIL returning rc
               end-call
             when "lorentz_sigma"
               call "rm_chemprops_lorentz_sigma_f32" using
                   by value af(1) bf(1)
                   by reference out32 RM-DETAIL returning rc
               end-call
             when "berthelot_epsilon"
               call "rm_chemprops_berthelot_epsilon_f32" using
                   by value af(1) bf(1) ef(1)
                   by reference out32 RM-DETAIL returning rc
               end-call
             when other
               add 1 to problems
           end-evaluate.
