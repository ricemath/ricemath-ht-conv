Imports System
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.HtConv

Module Tests
    Private Root As String = FindRoot()

    Function Main() As Integer
        If String.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_HT_CONV_LIB")) Then
            Dim built As String = Path.Combine(Root, "target", "release", "libricemath_ht_conv_capi.so")
            If File.Exists(built) Then
                Environment.SetEnvironmentVariable("RICEMATH_HT_CONV_LIB", built)
            End If
        End If

        Dim failures As Integer = 0
        Dim tests As (String, Action)() = {
            ("numbers only (f64 replay)", AddressOf ReplayDouble),
            ("Single (f32 replay)", AddressOf ReplaySingle),
            ("array (propagate with arrays)", AddressOf ArrayForm),
            ("structure (Estimate record)", AddressOf StructureForm),
            ("measured number with standard deviation", AddressOf MeasuredForm),
            ("rejected input", AddressOf RejectedInput),
            ("page function names exist", AddressOf PageNames),
            ("page example output", AddressOf PageExample)
        }
        For Each t As (String, Action) In tests
            Try
                t.Item2()()
                Console.WriteLine("PASS " & t.Item1)
            Catch e As Exception
                failures += 1
                Console.WriteLine("FAIL " & t.Item1 & ": " & e.Message)
            End Try
        Next
        Return If(failures = 0, 0, 1)
    End Function

    Private Function FindRoot() As String
        Dim dir As String = AppContext.BaseDirectory
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi", "include", "ricemath_htconv.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then Throw New InvalidOperationException("repository root not found")
        Return dir
    End Function

    Private Sub Check(ok As Boolean, what As String)
        If Not ok Then Throw New InvalidOperationException(what)
    End Sub

    Private Function Num(s As String) As Double
        Return Double.Parse(s.Replace("inf", "Infinity").Replace("nan", "NaN"), CultureInfo.InvariantCulture)
    End Function

    ' One row of tests/fixtures/values.tsv for colburn_nusselt, same tolerance as the C# test.
    Private Sub ReplayDouble()
        Dim n As Integer = 0
        For Each line As String In File.ReadLines(Path.Combine(Root, "tests", "fixtures", "values.tsv"))
            If Not line.StartsWith("colburn_nusselt" & vbTab, StringComparison.Ordinal) Then Continue For
            Dim row As String() = line.Split(vbTab(0))
            Dim a As Double = Num(row(2))
            Dim b As Double = Num(row(3))
            If row(7) <> "-" Then
                Dim e As HtConvException = Capture(Sub() HtConv.ColburnNusselt(a, b))
                Check(e.Kind = ErrorKind.InvalidInput OrElse e.Kind = ErrorKind.NoValue, "kind " & e.Kind.ToString())
            Else
                Dim est As Estimate = HtConv.ColburnNusselt(a, b)
                Dim tol As Double = Num(row(11)) * Math.Pow(2, -52) * Num(row(10))
                Check(Math.Abs(est.Value - Num(row(8))) <= tol, "value " & est.Value.ToString(CultureInfo.InvariantCulture))
            End If
            n += 1
        Next
        Check(n > 10, "rows replayed: " & n)
    End Sub

    Private Sub ReplaySingle()
        Dim n As Integer = 0
        For Each line As String In File.ReadLines(Path.Combine(Root, "tests", "fixtures", "values_f32.tsv"))
            If Not line.StartsWith("colburn_nusselt" & vbTab, StringComparison.Ordinal) Then Continue For
            Dim row As String() = line.Split(vbTab(0))
            If row(7) <> "-" Then Continue For
            Dim a As Single = CSng(Num(row(2)))
            Dim b As Single = CSng(Num(row(3)))
            Dim est As EstimateF32 = HtConv.ColburnNusselt(a, b)
            Dim tol As Double = Num(row(11)) * Math.Pow(2, -23) * Num(row(10))
            Check(Math.Abs(CDbl(est.Value) - Num(row(8))) <= tol, "f32 value " & est.Value.ToString(CultureInfo.InvariantCulture))
            n += 1
        Next
        Check(n > 10, "f32 rows replayed: " & n)
    End Sub

    Private Function Reference(name As String) As String()
        For Each line As String In File.ReadLines(Path.Combine(Root, "tests", "data", "uncertain_reference.tsv")).Skip(1)
            Dim c As String() = line.Split(vbTab(0))
            If c(0) = name Then Return c
        Next
        Throw New InvalidOperationException("no reference row " & name)
    End Function

    ' Array form: values, standard deviations and a correlation matrix as arrays.
    Private Sub ArrayForm()
        Dim c As String() = Reference("colburn_nusselt")
        Dim x As Double() = c(1).Split(","c).Select(AddressOf Num).ToArray()
        Dim want As Double = Num(c(2))
        Dim r As UncertainEstimate = HtConv.ColburnNusseltPropagate(x, New Double() {0.0, 0.0}, Array.Empty(Of Double)())
        Check(Math.Abs(r.Value / want - 1.0) <= 1.0E-9, "array value " & r.Value.ToString(CultureInfo.InvariantCulture))
        Check(r.StdDev = 0.0, "array std_dev")
    End Sub

    Private Sub StructureForm()
        Dim e As Estimate = HtConv.ColburnNusselt(20000.0, 0.8)
        Dim same As Estimate = HtConv.ColburnNusselt(20000.0, 0.8)
        Check(e = same AndAlso e.OutOfRange = 0, "record equality")
    End Sub

    Private Sub MeasuredForm()
        Dim c As String() = Reference("colburn_nusselt")
        Dim x As Double() = c(1).Split(","c).Select(AddressOf Num).ToArray()
        Dim want As Double() = c(3).Split(","c).Select(AddressOf Num).ToArray()
        Dim r As UncertainEstimate = HtConv.ColburnNusselt(Measured.Exact(x(0)), Measured.Exact(x(1)))
        Check(Math.Abs(r.Value / Num(c(2)) - 1.0) <= 1.0E-9, "measured value")
        Check(r.StdDev = 0.0, "exact input has no deviation")
        For i As Integer = 0 To want.Length - 1
            Check(Math.Abs(r.Gradient(i) - want(i)) <= 1.0E-9 * Math.Max(Math.Abs(want(i)), 1.0E-300), "gradient " & i)
        Next
        Dim m As UncertainEstimate = HtConv.ColburnNusselt(New Measured(20000.0, 200.0), New Measured(0.8, 0.06))
        Check(m.StdDev > 0.0, "std_dev positive")
    End Sub

    Private Sub RejectedInput()
        Dim e As HtConvException = Capture(Sub() HtConv.ColburnNusselt(-1.0, 0.7))
        Check(e.Kind = ErrorKind.InvalidInput, "kind " & e.Kind.ToString())
        Check(e.Field = "re" AndAlso e.ArgumentPosition = 0, "field " & e.Field)
        Check(HtConv.ColburnNusselt(1000.0, 0.7).Value > 0.0, "still works after the error")
    End Sub

    Private Function Capture(action As Action) As HtConvException
        Try
            action()
        Catch e As HtConvException
            Return e
        End Try
        Throw New InvalidOperationException("missing error")
    End Function

    Private Function PageText() As String
        Return File.ReadAllText(Path.Combine(Root, "vb", "README.md")).Replace(vbCrLf, vbLf)
    End Function

    ' Each "### Name" heading above the line "Not in this language:" must be a public method.
    Private Sub PageNames()
        Dim methods As New System.Collections.Generic.HashSet(Of String)(
            GetType(HtConv).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim n As Integer = 0
        For Each m As Match In Regex.Matches(PageText(), "^### (\w+)$", RegexOptions.Multiline)
            Check(methods.Contains(m.Groups(1).Value), "no method " & m.Groups(1).Value)
            n += 1
        Next
        Check(n > 100, "names on the page: " & n)
    End Sub

    ' The first output block of the page equals the output of the first call of the example.
    Private Sub PageExample()
        Dim e As Estimate = HtConv.DittusBoelterNusselt(10000.0, 0.7, HeatFlow.ToFluid)
        Dim line As String = String.Format(CultureInfo.InvariantCulture, "Nusselt = {0:F4}, out of range = {1}", e.Value, e.OutOfRange)
        Check(PageText().Contains(line & vbLf), "page output differs: " & line)
    End Sub
End Module
