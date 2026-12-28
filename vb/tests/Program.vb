' Copyright (c) 2026 Kevin J. Rice
' Visual Basic checks over the C# assembly. One call of each form is compared
' with the data that the C# tests replay, at the tolerance of the C# tests.
Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports RiceMath.PlatesShells

Namespace VbChecks
    Public Module Program
        Private failures As Integer

        Private Sub Require(condition As Boolean, message As String)
            If Not condition Then
                failures += 1
                Console.Error.WriteLine("FAIL: " & message)
            End If
        End Sub

        Private Function FindRoot() As String
            Dim dir As DirectoryInfo = New DirectoryInfo(AppContext.BaseDirectory)
            While dir IsNot Nothing
                If File.Exists(Path.Combine(dir.FullName, "capi", "include", "ricemath_platesshells.h")) Then
                    Return dir.FullName
                End If
                dir = dir.Parent
            End While
            Throw New InvalidOperationException("repository root not found")
        End Function

        Private Function Number(text As String) As Double
            Select Case text.ToLowerInvariant()
                Case "nan"
                    Return Double.NaN
                Case "inf"
                    Return Double.PositiveInfinity
                Case "-inf"
                    Return Double.NegativeInfinity
                Case Else
                    Return Double.Parse(text, CultureInfo.InvariantCulture)
            End Select
        End Function

        Private Function Numbers(text As String) As Double()
            Return text.Split(","c).Select(Function(t) Number(t)).ToArray()
        End Function


        ' One function for each form, for the Double and the Single case.
        Private Function Calculate(name As String, f32 As Boolean, edge As Edge, a As Double()) As Double()
            Select Case name
                Case "sphere_pressure"
                    If f32 Then
                        Dim rf As Result2F32 = PlatesShells.SpherePressure(CSng(a(0)), CSng(a(1)))
                        Return {rf.NMeridian, rf.NHoop}
                    End If
                    Dim r As Result2 = PlatesShells.SpherePressure(a(0), a(1))
                    Return {r.NMeridian, r.NHoop}
                Case "circular_uniform"
                    If f32 Then
                        Dim pf As New PlateF32(CSng(a(0)), CSng(a(1)), CSng(a(2)))
                        Dim rf As Result5F32 = PlatesShells.CircularUniform(pf, edge, CSng(a(3)), CSng(a(4)), CSng(a(5)))
                        Return {rf.W, rf.Slope, rf.Mr, rf.Mt, rf.Shear}
                    End If
                    Dim p As New Plate(a(0), a(1), a(2))
                    Dim r5 As Result5 = PlatesShells.CircularUniform(p, edge, a(3), a(4), a(5))
                    Return {r5.W, r5.Slope, r5.Mr, r5.Mt, r5.Shear}
                Case "navier_uniform"
                    If f32 Then
                        Dim pf As New PlateF32(CSng(a(0)), CSng(a(1)), CSng(a(2)))
                        Dim rf As ResultMomentsF32 = PlatesShells.NavierUniform(pf, New Single() {CSng(a(3)), CSng(a(4))}, CSng(a(5)), New Single() {CSng(a(6)), CSng(a(7))}, CUInt(a(8)))
                        Return {rf.W, rf.Mx, rf.My, rf.Mxy}
                    End If
                    Dim p As New Plate(a(0), a(1), a(2))
                    Dim rm As ResultMoments = PlatesShells.NavierUniform(p, New Double() {a(3), a(4)}, a(5), New Double() {a(6), a(7)}, CUInt(a(8)))
                    Return {rm.W, rm.Mx, rm.My, rm.Mxy}
                Case Else
                    Return Nothing
            End Select
        End Function

        ' Given the replay rows of three functions, when Visual Basic calls them,
        ' then each value agrees at the tolerance of the C# test, and each rejection has kind and field.
        Private Sub Replay(root As String, f32 As Boolean)
            Dim rows As Integer = 0
            Dim errors As Integer = 0
            Dim seen As New HashSet(Of String)()
            Dim ulp As Double = If(f32, CDbl(MathF.BitIncrement(1.0F) - 1.0F), Math.BitIncrement(1.0) - 1.0)
            Dim path As String = Global.System.IO.Path.Combine(root, "tests", "fixtures", If(f32, "cases_f32.tsv", "cases.tsv"))
            For Each line As String In File.ReadLines(path)
                If line.StartsWith("#", StringComparison.Ordinal) OrElse line.StartsWith("function", StringComparison.Ordinal) Then
                    Continue For
                End If
                Dim c As String() = line.Split(ControlChars.Tab)
                If c(0) <> "sphere_pressure" AndAlso c(0) <> "circular_uniform" AndAlso c(0) <> "navier_uniform" Then
                    Continue For
                End If
                Dim id As String = c(0) & ":" & c(1) & ":" & c(2) & ":" & c(4) & ":" & f32.ToString()
                Dim inputs As Double() = Numbers(c(3))
                Try
                    Dim result As Double() = Calculate(c(0), f32, If(c(1) = "clamped", Edge.Clamped, Edge.SimplySupported), inputs)
                    Require(c(5) = "-", id & " expected rejection")
                    Dim got As Double = result(Integer.Parse(c(4), CultureInfo.InvariantCulture))
                    Dim expected As Double = Number(c(6))
                    Dim bound As Double = Number(c(8)) * ulp * Number(c(7))
                    Require(Double.IsFinite(got) AndAlso Math.Abs(got - expected) <= bound, id & " got=" & got.ToString(inv) & " expected=" & expected.ToString(inv))
                Catch failure As PlatesException
                    Require(c(5) <> "-", id & " unexpected " & failure.Message)
                    Require(failure.Kind = ErrorKind.InvalidInput, id & " error kind")
                    Require(failure.Field = c(5).Split(":"c)(1), id & " error field " & failure.Message)
                    Require(failure.Reason.Length > 0, id & " reason")
                    errors += 1
                End Try
                seen.Add(c(0))
                rows += 1
            Next
            Require(seen.Count = 3 AndAlso rows > 100 AndAlso errors > 0, "replay coverage " & seen.Count.ToString(inv) & " " & rows.ToString(inv))
            Console.WriteLine("replay " & If(f32, "single", "double") & ": " & rows.ToString(inv) & " rows, " & errors.ToString(inv) & " errors")
        End Sub

        Private ReadOnly inv As CultureInfo = CultureInfo.InvariantCulture

        Private Function Close(actual As Double, expected As Double) As Boolean
            Return Math.Abs(actual - expected) <= 1.0E-9 * Math.Max(Math.Abs(expected), 1.0E-13)
        End Function

        ' Given the reference rows of numbers with a standard deviation, when Visual Basic calls
        ' circular_uniform and sphere_pressure, then value, std_dev and gradient agree.
        Private Sub Uncertain(root As String)
            Dim rows As Integer = 0
            For Each line As String In File.ReadLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv"))
                If line.StartsWith("#", StringComparison.Ordinal) OrElse line.StartsWith("function", StringComparison.Ordinal) Then
                    Continue For
                End If
                Dim c As String() = line.Split(ControlChars.Tab)
                If c(0) <> "circular_uniform" AndAlso c(0) <> "sphere_pressure" Then
                    Continue For
                End If
                Dim x As Double() = Numbers(c(2))
                Dim u As Double() = Numbers(c(3))
                Dim index As Integer = Integer.Parse(c(4), inv)
                Dim id As String = c(0) & ":" & c(1) & ":" & index.ToString(inv)
                Dim output As UncertainOutput
                If c(0) = "circular_uniform" Then
                    Dim mp As New MeasuredPlate(New Measured(x(0), u(0)), New Measured(x(1), u(1)), New Measured(x(2), u(2)))
                    Dim edge As Edge = If(c(1) = "ss", Edge.SimplySupported, Edge.Clamped)
                    Dim r As Uncertain5 = PlatesShells.CircularUniform(mp, edge, New Measured(x(3), u(3)), New Measured(x(4), u(4)), New Measured(x(5), u(5)))
                    Dim all5 As UncertainOutput() = {r.W, r.Slope, r.Mr, r.Mt, r.Shear}
                    output = all5(index)
                Else
                    Dim r As Uncertain2 = PlatesShells.SpherePressure(New Measured(x(0), u(0)), New Measured(x(1), u(1)))
                    Dim all2 As UncertainOutput() = {r.NMeridian, r.NHoop}
                    output = all2(index)
                End If
                Dim plain As Double() = Calculate(c(0), False, If(c(1) = "ss", Edge.SimplySupported, Edge.Clamped), x)
                Require(BitConverter.DoubleToInt64Bits(output.Value) = BitConverter.DoubleToInt64Bits(plain(index)), id & " value bits")
                Require(Close(output.Value, Number(c(5))), id & " value")
                Require(Close(output.StdDev, Number(c(7))), id & " std_dev")
                Dim expected As Double() = Numbers(c(6))
                Dim gradient As Double() = output.Gradient
                Require(gradient.Length = expected.Length, id & " gradient length")
                For i As Integer = 0 To Math.Min(gradient.Length, expected.Length) - 1
                    Require(Close(gradient(i), expected(i)), id & " gradient " & i.ToString(inv))
                Next
                rows += 1
            Next
            Require(rows >= 5, "uncertain rows " & rows.ToString(inv))
            Console.WriteLine("uncertain: " & rows.ToString(inv) & " reference rows")
        End Sub

        ' Given a rejected input, when Visual Basic calls the function, then it catches
        ' PlatesException with the kind and the field.
        Private Sub Rejected()
            Dim caught As PlatesException = Nothing
            Try
                PlatesShells.SpherePressure(100.0, -1.0)
            Catch failure As PlatesException
                caught = failure
            End Try
            Require(caught IsNot Nothing, "no exception for a negative radius")
            If caught IsNot Nothing Then
                Require(caught.Kind = ErrorKind.InvalidInput, "error kind " & caught.Kind.ToString())
                Require(caught.Field = "radius", "error field " & caught.Field)
            End If
            Try
                Dim bad As New Measured(1.0, -1.0)
                Require(bad.StdDev < 0.0, "negative std_dev accepted")
            Catch failure As PlatesException
                Require(failure.Kind = ErrorKind.BadStdDev, "bad std_dev kind")
            End Try
            Console.WriteLine("errors ok")
        End Sub

        ' Given the page vb/README.md, when each function name of its table is looked up,
        ' then the assembly has a public static method of that name.
        Private Sub Page(root As String)
            Dim text As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
            Dim methods As New HashSet(Of String)(GetType(PlatesShells).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
            Dim count As Integer = 0
            For Each line As String In text.Split(ControlChars.Lf)
                If Not line.StartsWith("| `", StringComparison.Ordinal) Then
                    Continue For
                End If
                Dim name As String = line.Substring(3, line.IndexOf("`", 3, StringComparison.Ordinal) - 3)
                Require(methods.Contains(name), "the page names a function that the assembly lacks: " & name)
                count += 1
            Next
            Require(count >= 20, "page table lines " & count.ToString(inv))
            Console.WriteLine("page: " & count.ToString(inv) & " functions exist")
        End Sub

        Public Function Main() As Integer
            Dim root As String = FindRoot()
            If String.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_PLATES_SHELLS_LIB")) Then
                Environment.SetEnvironmentVariable("RICEMATH_PLATES_SHELLS_LIB", Path.Combine(root, "target", "release", "libricemath_plates_shells_capi.so"))
            End If
            Try
                Replay(root, False)
                Replay(root, True)
                Uncertain(root)
                Rejected()
                Page(root)
            Catch failure As Exception
                Require(False, "unexpected exception: " & failure.ToString())
            End Try
            Console.WriteLine(If(failures = 0, "vb tests passed", "vb tests failed: " & failures.ToString(inv)))
            Return If(failures = 0, 0, 1)
        End Function
    End Module
End Namespace
