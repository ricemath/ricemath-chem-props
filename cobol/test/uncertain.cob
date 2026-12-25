      *> Checks the -U paragraphs against tests/data/uncertain_reference.tsv, and the
      *> correlation, exact input, error and unavailable cases. Run from the repository root.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCERTAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT REF-FILE ASSIGN TO DYNAMIC REF-PATH
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS REF-FS.
       DATA DIVISION.
       FILE SECTION.
       FD REF-FILE.
       01 REF-LINE PIC X(4096).
       WORKING-STORAGE SECTION.
       COPY RMCPCODE.
       COPY RMCPDET.
       COPY RMCPUNC.
       01 REF-PATH PIC X(256) VALUE "tests/data/uncertain_reference.tsv".
       01 REF-FS PIC XX.
       01 TAB-CHAR PIC X VALUE X"09".
       01 REF-NAME PIC X(64).
       01 REF-KNOWN USAGE BINARY-LONG.
       01 REF-FIELD PIC X(80) OCCURS 40 TIMES.
       01 REF-PTR USAGE BINARY-LONG.
       01 REF-COUNT USAGE BINARY-LONG.
       01 FLD USAGE BINARY-LONG.
       01 NUM USAGE BINARY-LONG.
       01 I USAGE BINARY-LONG.
       01 J USAGE BINARY-LONG.
       01 ROWS USAGE BINARY-LONG VALUE 0.
       01 PROBLEMS USAGE BINARY-LONG VALUE 0.
       01 WANT USAGE COMP-2.
       01 GOT USAGE COMP-2.
       01 TOL USAGE COMP-2.
       01 VAR USAGE COMP-2.
       01 SUMSQ USAGE COMP-2.
       01 KIND USAGE BINARY-LONG.
       01 PLAIN-OUT USAGE COMP-2.
       01 PLAIN-X USAGE COMP-2.
       01 NAN-BITS PIC X(8) VALUE X"000000000000F87F".
       01 NAN-D REDEFINES NAN-BITS USAGE COMP-2.
       01 INF-BITS PIC X(8) VALUE X"000000000000F07F".
       01 INF-D REDEFINES INF-BITS USAGE COMP-2.
       LINKAGE SECTION.
       COPY RMCPUNL.
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE 1.0E-9 TO TOL
           OPEN INPUT REF-FILE
           IF REF-FS NOT = "00"
               DISPLAY "cannot open " REF-PATH
               PERFORM FAILED
               STOP RUN RETURNING 1
           END-IF
           PERFORM UNTIL REF-FS NOT = "00"
               READ REF-FILE
               IF REF-FS = "00" AND REF-LINE(1:1) NOT = "#"
                   PERFORM ONE-ROW
               END-IF
           END-PERFORM
           CLOSE REF-FILE
           IF ROWS < 38
               DISPLAY "too few reference rows " ROWS
               PERFORM FAILED
           END-IF
           PERFORM CORRELATION-CASES
           PERFORM ERROR-CASES
           PERFORM NOTE-CASES
           PERFORM PLAIN-BITS-CASE
           IF PROBLEMS = 0
               DISPLAY "cobol uncertain ok: " ROWS " reference rows"
               STOP RUN RETURNING 0
           END-IF
           DISPLAY "cobol uncertain failed: " PROBLEMS
           STOP RUN RETURNING 1
           .

       ONE-ROW.
           MOVE SPACES TO REF-NAME
           MOVE 1 TO REF-PTR
           MOVE 0 TO REF-COUNT
           PERFORM UNTIL REF-PTR > 4096 OR REF-COUNT >= 40
               ADD 1 TO REF-COUNT
               MOVE SPACES TO REF-FIELD(REF-COUNT)
               UNSTRING REF-LINE DELIMITED BY TAB-CHAR OR SPACE
                   INTO REF-FIELD(REF-COUNT) WITH POINTER REF-PTR
               IF REF-FIELD(REF-COUNT) = SPACES
                   SUBTRACT 1 FROM REF-COUNT
                   MOVE 4097 TO REF-PTR
               END-IF
           END-PERFORM
           MOVE REF-FIELD(1) TO REF-NAME
           MOVE FUNCTION NUMVAL(REF-FIELD(2)) TO NUM
           MOVE 1 TO REF-KNOWN
           IF REF-NAME(1:1) = SPACE
               MOVE 0 TO REF-KNOWN
           END-IF
           MOVE 0 TO FLD
           INSPECT REF-NAME TALLYING FLD FOR ALL "_propagate"
           IF FLD = 0 OR REF-NAME(1:11) = "record_eval"
               EXIT PARAGRAPH
           END-IF
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NUM
               MOVE FUNCTION NUMVAL-F(REF-FIELD(2 + I)) TO RMU-X(I)
               COMPUTE RMU-U(I) = FUNCTION ABS(RMU-X(I)) * 1.0E-6
           END-PERFORM
           MOVE 0 TO RMU-USE-CORR
           PERFORM CALL-BY-NAME
           ADD 1 TO ROWS
           IF REF-KNOWN = 0 OR RMU-RC NOT = 0
               DISPLAY "row failed: " REF-NAME " rc " RMU-RC
               PERFORM FAILED
               EXIT PARAGRAPH
           END-IF
           MOVE FUNCTION NUMVAL-F(REF-FIELD(3 + NUM)) TO WANT
           MOVE RMU-VALUE TO GOT
           PERFORM CLOSE-ENOUGH
           MOVE 0 TO SUMSQ
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NUM
               MOVE FUNCTION NUMVAL-F(REF-FIELD(3 + NUM + I)) TO WANT
               MOVE RMU-GRAD(I) TO GOT
               PERFORM CLOSE-ENOUGH
               COMPUTE SUMSQ = SUMSQ + (WANT * RMU-U(I)) ** 2
           END-PERFORM
           MOVE FUNCTION SQRT(SUMSQ) TO WANT
           MOVE RMU-STD-DEV TO GOT
           IF RMU-NOTE = 0
               PERFORM CLOSE-ENOUGH
           END-IF
           .

       CLOSE-ENOUGH.
           IF FUNCTION ABS(GOT - WANT) > TOL * (FUNCTION ABS(WANT) + 1.0E-300)
               DISPLAY "mismatch " REF-NAME " want " WANT " got " GOT
               PERFORM FAILED
           END-IF
           .

       CALL-BY-NAME.
           COPY RMCPUND.
           .

       CORRELATION-CASES.
      *> antoine_pressure(a, b, c, t): variance = sum g(i) g(j) u(i) u(j) r(i,j).
           MOVE 5.0 TO RMU-X(1)
           MOVE 1200.0 TO RMU-X(2)
           MOVE -40.0 TO RMU-X(3)
           MOVE 350.0 TO RMU-X(4)
           MOVE 0.01 TO RMU-U(1)
           MOVE 2.0 TO RMU-U(2)
           MOVE 0.5 TO RMU-U(3)
           MOVE 0.1 TO RMU-U(4)
      *> independent: identity is the default
           MOVE 0 TO RMU-USE-CORR
           PERFORM ANTOINE-PRESSURE-U
           PERFORM CHECK-RC-OK
           MOVE RMU-STD-DEV TO WANT
           MOVE 1 TO RMU-USE-CORR
           PERFORM IDENTITY-R
           PERFORM ANTOINE-PRESSURE-U
           PERFORM CHECK-RC-OK
           MOVE RMU-STD-DEV TO GOT
           PERFORM CLOSE-ENOUGH
      *> correlated
           MOVE 0.3 TO RMU-R(2)
           MOVE 0.3 TO RMU-R(5)
           MOVE -0.4 TO RMU-R(12)
           MOVE -0.4 TO RMU-R(15)
           PERFORM ANTOINE-PRESSURE-U
           PERFORM CHECK-RC-OK
           MOVE RMU-STD-DEV TO GOT
           PERFORM SUM-VARIANCE
           MOVE FUNCTION SQRT(VAR) TO WANT
           PERFORM CLOSE-ENOUGH
      *> partly exact: the exact input adds nothing
           MOVE 0 TO RMU-U(2)
           PERFORM ANTOINE-PRESSURE-U
           PERFORM CHECK-RC-OK
           MOVE RMU-STD-DEV TO GOT
           PERFORM SUM-VARIANCE
           MOVE FUNCTION SQRT(VAR) TO WANT
           PERFORM CLOSE-ENOUGH
      *> entirely exact
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
               MOVE 0 TO RMU-U(I)
           END-PERFORM
           PERFORM ANTOINE-PRESSURE-U
           PERFORM CHECK-RC-OK
           IF RMU-STD-DEV NOT = 0
               DISPLAY "exact inputs gave std_dev " RMU-STD-DEV
               PERFORM FAILED
           END-IF
           MOVE 0 TO RMU-USE-CORR
           .

       IDENTITY-R.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 16
               MOVE 0 TO RMU-R(I)
           END-PERFORM
           PERFORM VARYING I FROM 0 BY 1 UNTIL I > 3
               MOVE 1 TO RMU-R(I * 4 + I + 1)
           END-PERFORM
           .

       SUM-VARIANCE.
           MOVE 0 TO VAR
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
               PERFORM VARYING J FROM 1 BY 1 UNTIL J > 4
                   COMPUTE VAR = VAR + RMU-GRAD(I) * RMU-GRAD(J)
                       * RMU-U(I) * RMU-U(J) * RMU-R((I - 1) * 4 + J)
               END-PERFORM
           END-PERFORM
           .

       CHECK-RC-OK.
           IF RMU-RC NOT = 0
               DISPLAY "unexpected status " RMU-RC
               PERFORM FAILED
           END-IF
           .

       ERROR-CASES.
           MOVE 0 TO RMU-USE-CORR
      *> invalid deviations name std_dev
           MOVE 10.0 TO RMU-X(1)
           MOVE -1.0 TO RMU-U(1)
           PERFORM CG-TC-U
           PERFORM CHECK-STD-DEV-ERROR
           MOVE INF-D TO RMU-U(1)
           PERFORM CG-TC-U
           PERFORM CHECK-STD-DEV-ERROR
           MOVE NAN-D TO RMU-U(1)
           PERFORM CG-TC-U
           PERFORM CHECK-STD-DEV-ERROR
      *> an invalid nominal input gives the reason of the core
           MOVE -1.0 TO RMU-X(1)
           MOVE 0.1 TO RMU-U(1)
           PERFORM CG-TC-U
           CALL "rm_chemprops_error_kind" USING BY VALUE RMU-RC
               RETURNING KIND
           IF RMU-RC = 0 OR KIND NOT = RM-CHEMPROPS-INVALID-INPUT
               DISPLAY "invalid nominal not reported " RMU-RC
               PERFORM FAILED
           END-IF
           IF RM-DETAIL-FIELD(1:7) = "std_dev"
               DISPLAY "wrong field " RM-DETAIL-FIELD
               PERFORM FAILED
           END-IF
      *> a pole: the only output is unavailable, so the status is an error
           MOVE -0.1 TO RMU-X(1)
           MOVE 0.01 TO RMU-U(1)
           PERFORM CG-PC-U
           IF RMU-RC = 0
               DISPLAY "pole not reported"
               PERFORM FAILED
           END-IF
           .

       CHECK-STD-DEV-ERROR.
           CALL "rm_chemprops_error_kind" USING BY VALUE RMU-RC
               RETURNING KIND
           IF RMU-RC = 0 OR KIND NOT = RM-CHEMPROPS-INVALID-INPUT
               OR RM-DETAIL-FIELD(1:7) NOT = "std_dev"
               DISPLAY "std_dev not named, status " RMU-RC
               PERFORM FAILED
           END-IF
           .

       NOTE-CASES.
      *> exact deviation 0: no warning, empty text
           MOVE 0 TO RMU-USE-CORR
           MOVE 100.0 TO RMU-X(1)
           MOVE 1.0 TO RMU-U(1)
           PERFORM JOBACK-TB-U
           PERFORM CHECK-RC-OK
           IF RMU-NOTE NOT = 0
               DISPLAY "unexpected note " RMU-NOTE
               PERFORM FAILED
           END-IF
      *> near the input limit sum >= -198
           MOVE -197.0 TO RMU-X(1)
           MOVE 1.0 TO RMU-U(1)
           PERFORM JOBACK-TB-U
           PERFORM CHECK-RC-OK
           IF RMU-NOTE = 0
               DISPLAY "near_limit note missing"
               PERFORM FAILED
           END-IF
           PERFORM NOTE-TEXT-U
           IF RMU-NOTE-TEXT(1:10) NOT = "near_limit"
               DISPLAY "note text: " RMU-NOTE-TEXT
               PERFORM FAILED
           END-IF
           .

       PLAIN-BITS-CASE.
      *> the nominal value of -U equals the plain call, bit for bit
           MOVE 10.0 TO PLAIN-X
           MOVE LOW-VALUES TO RM-DETAIL
           CALL "rm_chemprops_cg_tc" USING BY VALUE PLAIN-X
               BY REFERENCE PLAIN-OUT RM-DETAIL RETURNING RMU-RC
           PERFORM CHECK-RC-OK
           MOVE PLAIN-X TO RMU-X(1)
           MOVE 0.01 TO RMU-U(1)
           PERFORM CG-TC-U
           IF PLAIN-OUT NOT = RMU-VALUE
               DISPLAY "nominal differs from the plain call "
                   PLAIN-OUT " " RMU-VALUE
               PERFORM FAILED
           END-IF
           .

       FAILED.
           ADD 1 TO PROBLEMS
           .

       COPY RMCPUNP.
