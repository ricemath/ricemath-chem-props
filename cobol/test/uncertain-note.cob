      *> Example: a plain call, then the same call with -U, and a check of the note.
      *> joback_tb needs a sum of at least -198. A sum of -197 with a standard deviation of 1
      *> is valid, but its interval of two standard deviations leaves the range.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCERTAIN-NOTE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMCPCODE.
       COPY RMCPDET.
       COPY RMCPUNC.
       01 SUM-IN USAGE COMP-2.
       01 PLAIN-OUT USAGE COMP-2.
       01 RC USAGE BINARY-LONG.
       LINKAGE SECTION.
       COPY RMCPUNL.
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE -197.0 TO SUM-IN
           MOVE LOW-VALUES TO RM-DETAIL
           CALL "rm_chemprops_joback_tb" USING BY VALUE SUM-IN
               BY REFERENCE PLAIN-OUT RM-DETAIL RETURNING RC
           IF RC NOT = RM-CHEMPROPS-OK
               DISPLAY "plain call failed"
               STOP RUN RETURNING 1
           END-IF
           MOVE SUM-IN TO RMU-X(1)
           MOVE 1.0 TO RMU-U(1)
           PERFORM JOBACK-TB-U
           IF RMU-RC NOT = RM-CHEMPROPS-OK OR RMU-VALUE NOT = PLAIN-OUT
               OR RMU-STD-DEV <= 0 OR RMU-NOTE NOT = RMU-NOTE-NEAR-LIMIT * 257
               DISPLAY "uncertain call failed, note " RMU-NOTE
               STOP RUN RETURNING 1
           END-IF
           PERFORM NOTE-TEXT-U
           DISPLAY "value " RMU-VALUE " std_dev " RMU-STD-DEV
           DISPLAY "note " RMU-NOTE-TEXT
           IF RMU-NOTE-TEXT(1:10) NOT = "near_limit"
               STOP RUN RETURNING 1
           END-IF
           STOP RUN RETURNING 0
           .
       COPY RMCPUNP.
