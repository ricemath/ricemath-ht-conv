Imports System
Imports RiceMath.HtConv

Module Example
    Sub Main()
        Dim e As Estimate = HtConv.DittusBoelterNusselt(10000.0, 0.7, HeatFlow.ToFluid)
        Console.WriteLine("Nusselt = {0:F4}, out of range = {1}", e.Value, e.OutOfRange)

        Try
            HtConv.DittusBoelterNusselt(-1.0, 0.7, HeatFlow.ToFluid)
        Catch ex As HtConvException
            Console.WriteLine("{0} at argument {1}, field {2}: {3}", ex.Kind, ex.ArgumentPosition, ex.Field, ex.Reason)
        End Try

        Dim r As UncertainEstimate = HtConv.ColburnNusselt(New Measured(20000.0, 200.0), New Measured(0.8, 0.06))
        Console.WriteLine("value = {0:F4}, std_dev = {1:F4}", r.Value, r.StdDev)
        For Each w As String In r.Warnings
            Console.WriteLine(w)
        Next
    End Sub
End Module
