' Copyright (c) 2026 Kevin J. Rice
Imports System.Globalization
Imports RiceMath.PlatesShells

Namespace Example
    Public Module Program
        Public Sub Main()
            Dim inv As CultureInfo = CultureInfo.InvariantCulture
            Dim plate As New Plate(210000000000.0, 0.01, 0.3)
            Dim result As Result5 = PlatesShells.CircularUniform(plate, Edge.Clamped, 0.5, 10000.0, 0.0)
            Console.WriteLine("w=" & result.W.ToString("F10", inv) & " mr=" & result.Mr.ToString("F3", inv))
            Try
                PlatesShells.SpherePressure(100.0, -1.0)
            Catch failure As PlatesException
                Console.WriteLine(failure.Kind.ToString() & ": " & failure.Field)
            End Try
            Dim measured As New MeasuredPlate(Measured.Exact(210000000000.0), Measured.Exact(0.01), Measured.Exact(0.3))
            Dim uncertain As Uncertain5 = PlatesShells.CircularUniform(
                measured, Edge.Clamped, Measured.Exact(0.5), New Measured(10000.0, 500.0), Measured.Exact(0.0))
            Console.WriteLine("w=" & uncertain.W.Value.ToString("F10", inv) & " std_dev=" & uncertain.W.StdDev.ToString("F10", inv))
        End Sub
    End Module
End Namespace
