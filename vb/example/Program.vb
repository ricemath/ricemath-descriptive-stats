Imports System
Imports RiceMath.DescriptiveStats

Module Example
    Sub Main()
        Dim data As Double() = {4, 1, 3, 2}
        Console.WriteLine("mean: " & Stats.Mean(data).ToString(Globalization.CultureInfo.InvariantCulture))
        Console.WriteLine("quantile: " & Stats.Quantile(data, 0.75, 6).ToString(Globalization.CultureInfo.InvariantCulture))
        Try
            Stats.Mean(New Double() {})
        Catch failure As StatsException
            Console.WriteLine(failure.Kind.ToString() & ": " & failure.Field & ": " & failure.Reason)
        End Try
    End Sub
End Module
