Imports System.Globalization
Imports System.IO
Imports System.Text.RegularExpressions
Imports RiceMath.ChemProps

' Visual Basic tests over the C# assembly: one function of each form, the error, and the page.
Module Program
    Private failures As Integer
    Private root As String = ""
    Private ReadOnly cases As New Dictionary(Of String, Dictionary(Of String, String))

    Private Sub Check(ok As Boolean, what As String)
        If Not ok Then
            Console.Error.WriteLine("FAILED: " & what)
            failures += 1
        End If
    End Sub

    Private Function Num(s As String) As Double
        Select Case s
            Case "-", "nan"
                Return Double.NaN
            Case "inf"
                Return Double.PositiveInfinity
            Case "-inf"
                Return Double.NegativeInfinity
            Case Else
                Return Double.Parse(s, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function Vec(s As String) As Double()
        Return Array.ConvertAll(s.Split(","c), AddressOf Num)
    End Function

    Private Function Rows(fileName As String) As List(Of String())
        Dim result As New List(Of String())
        Dim head As Boolean = True
        For Each line As String In File.ReadAllLines(Path.Combine(root, "tests/fixtures", fileName))
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.Length = 0 Then Continue For
            If head Then
                head = False
                Continue For
            End If
            result.Add(line.Split(ControlChars.Tab))
        Next
        Return result
    End Function

    Private Function Field(cs As String, name As String) As String
        Return cases(cs)(name)
    End Function

    ' Returns the value of the row through Visual Basic, or throws ChempropsException.
    Private Function Call64(key As String, row As String()) As Double
        Dim t As Double = Num(row(2))
        Select Case key
            Case "antoine_pressure"
                Return ChemProps.AntoinePressure(Num(Field(row(1), "a")), Num(Field(row(1), "b")), Num(Field(row(1), "c")), t)
            Case "dippr_100"
                Return ChemProps.Dippr100(Vec(Field(row(1), "c")), t)
            Case Else
                Throw New InvalidOperationException(key)
        End Select
    End Function

    Private Function Call32(key As String, row As String()) As Double
        Dim t As Single = CSng(Num(row(2)))
        Select Case key
            Case "antoine_pressure"
                Return ChemProps.AntoinePressure(CSng(Num(Field(row(1), "a"))), CSng(Num(Field(row(1), "b"))), CSng(Num(Field(row(1), "c"))), t)
            Case Else
                Throw New InvalidOperationException(key)
        End Select
    End Function

    ' Given the replay rows, when Visual Basic calls the function, then the value is inside the bound of the row.
    Private Sub Replay(fileName As String, f32 As Boolean, keys As String(), counts As Integer())
        Dim eps As Double = Math.Pow(2.0, If(f32, -23, -52))
        For Each row As String() In Rows(fileName)
            If Array.IndexOf(keys, row(0)) < 0 Then Continue For
            counts(0) += 1
            Dim at As String = $"{fileName} {row(0)} case {row(1)} t {row(2)}"
            Dim got As Double = Double.NaN
            Dim err As ChempropsException = Nothing
            Try
                got = If(f32, Call32(row(0), row), Call64(row(0), row))
            Catch e As ChempropsException
                err = e
            End Try
            If row(5) <> "-" Then
                counts(1) += 1
                If err Is Nothing Then
                    Check(False, at & ": expected error " & row(5))
                ElseIf row(5).StartsWith("InvalidInput:", StringComparison.Ordinal) Then
                    Check(err.Kind = ChempropsErrorKind.InvalidInput AndAlso err.Field = row(5).Substring("InvalidInput:".Length), at & ": " & err.Message)
                Else
                    Check(err.Kind = ChempropsErrorKind.NoValue, at & ": " & err.Message)
                End If
            ElseIf err IsNot Nothing Then
                Check(False, at & ": unexpected " & err.Message)
            Else
                Dim bound As Double = Num(row(8)) * eps * Num(row(7))
                Check(Math.Abs(got - Num(row(6))) <= bound, $"{at}: got {got} oracle {row(6)}")
            End If
        Next
    End Sub

    Private Sub ReplayAll()
        For Each row As String() In Rows("cases.tsv")
            If Not cases.ContainsKey(row(0)) Then cases(row(0)) = New Dictionary(Of String, String)
            cases(row(0))(row(1)) = row(2)
        Next
        Dim c64 As Integer() = {0, 0}
        Dim c32 As Integer() = {0, 0}
        Replay("values.tsv", False, {"antoine_pressure", "dippr_100"}, c64)
        Replay("values_f32.tsv", True, {"antoine_pressure"}, c32)
        Console.WriteLine($"replay f64 rows {c64(0)} error rows {c64(1)}; f32 rows {c32(0)} error rows {c32(1)}")
        Check(c64(0) > 10 AndAlso c32(0) > 10 AndAlso c64(1) > 0, "too few rows replayed")
    End Sub

    ' Given a record line, when Visual Basic parses and evaluates it, then it agrees with the plain call.
    Private Sub RecordForm()
        Dim rec As ChempropsRecord? = ChemProps.ParseRecord("example;;;p;antoine;250;450;5.0 1200.0 -40.0")
        Check(rec.HasValue, "record parsed")
        Dim plain As Double = ChemProps.RecordEval(rec.Value, 300.0)
        Dim direct As Double = ChemProps.AntoinePressure(5.0, 1200.0, -40.0, 300.0)
        Check(Math.Abs(plain - direct) <= 1.0E-12 * Math.Abs(direct), $"record value {plain} against {direct}")
        Check(rec.Value.Tmin = 250.0 AndAlso rec.Value.Tmax = 450.0, "record range")
    End Sub

    ' Given measured numbers, when Visual Basic calls the method, then the value has the bits of the plain call.
    Private Sub MeasuredForm()
        Dim plain As Double = ChemProps.AntoinePressure(4.5, 1500.0, -60.0, 300.0)
        Dim exact As Propagated = ChemProps.AntoinePressure(Measured.Exact(4.5), Measured.Exact(1500.0), Measured.Exact(-60.0), Measured.Exact(300.0))
        Check(exact.Value = plain AndAlso exact.StdDev = 0.0, "exact inputs")
        Dim r As Propagated = ChemProps.AntoinePressure(New Measured(4.5, 0.01), New Measured(1500.0, 5.0), Measured.Exact(-60.0), New Measured(300.0, 0.5))
        Check(r.Value = plain AndAlso r.StdDev > 0.0, "standard deviation")
        Check(Math.Abs(r.StdDev - 0.001086) < 5.0E-7, $"standard deviation {r.StdDev}")
        Dim bad As ChempropsException = Nothing
        Try
            Dim m As New Measured(1.0, -1.0)
        Catch e As ChempropsException
            bad = e
        End Try
        Check(bad IsNot Nothing AndAlso bad.Field = "std_dev" AndAlso bad.Kind = ChempropsErrorKind.InvalidInput, "negative standard deviation")
    End Sub

    ' Given a rejected input, when Visual Basic calls the function, then the exception has the kind and the field.
    Private Sub ErrorForm()
        Dim caught As ChempropsException = Nothing
        Try
            ChemProps.AntoinePressure(Double.NaN, 1500.0, -60.0, 300.0)
        Catch e As ChempropsException
            caught = e
        End Try
        Check(caught IsNot Nothing AndAlso caught.Kind = ChempropsErrorKind.InvalidInput AndAlso caught.Field = "a" AndAlso caught.Position = 0, "error kind and field")
    End Sub

    ' Given the page, when its function names are looked up, then each one exists in the assembly.
    Private Sub PageForm()
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb/README.md"))
        Dim names As New HashSet(Of String)
        For Each m As Match In Regex.Matches(page, "^\| `?([A-Z][A-Za-z0-9]*)`? \|", RegexOptions.Multiline)
            If m.Groups(1).Value <> "Function" Then names.Add(m.Groups(1).Value)
        Next
        Check(names.Count > 50, "the table of the page has few lines: " & names.Count)
        For Each n As String In names
            Check(GetType(ChemProps).GetMember(n).Length > 0, "the page names " & n & ", the assembly has no such function")
        Next
        Dim m1 As Match = Regex.Match(page, "<!-- expected output of the example -->\s*```text\n(.*?)```", RegexOptions.Singleline)
        Check(m1.Success AndAlso m1.Groups(1).Value.StartsWith(ChemProps.AntoinePressure(4.5, 1500.0, -60.0, 300.0).ToString("0.000000", CultureInfo.InvariantCulture) & vbLf, StringComparison.Ordinal), "example output on the page")
    End Sub

    Function Main() As Integer
        Dim dir As String = AppContext.BaseDirectory
        While Not (File.Exists(Path.Combine(dir, "Cargo.toml")) AndAlso Directory.Exists(Path.Combine(dir, "vb")))
            Dim parent As String = Path.GetDirectoryName(dir)
            If parent Is Nothing Then
                Console.Error.WriteLine("repository root not found")
                Return 1
            End If
            dir = parent
        End While
        root = dir
        ReplayAll()
        RecordForm()
        MeasuredForm()
        ErrorForm()
        PageForm()
        Console.WriteLine(If(failures = 0, "vb tests: ok", "vb tests: FAILED " & failures))
        Return If(failures = 0, 0, 1)
    End Function
End Module
