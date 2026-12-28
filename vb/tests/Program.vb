Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.DescriptiveStats

' Visual Basic checks of the C# assembly: one call of each form, with the data that the C# tests replay.
Module Program
    Private ReadOnly Samples As New Dictionary(Of String, Double())
    Private failures As Integer

    Private Sub Require(ok As Boolean, message As String)
        If Not ok Then
            failures += 1
            Console.Error.WriteLine("FAIL: " & message)
        End If
    End Sub

    Private Function Number(text As String) As Double
        Select Case text.ToLowerInvariant()
            Case "nan" : Return Double.NaN
            Case "inf", "+inf" : Return Double.PositiveInfinity
            Case "-inf" : Return Double.NegativeInfinity
            Case Else : Return Double.Parse(text, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function Rows(path As String) As List(Of String())
        Return File.ReadLines(path).Where(Function(l) l.Length > 0 AndAlso l(0) <> "#"c).Skip(1).Select(Function(l) l.Split(ControlChars.Tab)).ToList()
    End Function

    Private Sub LoadSamples()
        Dim lists As New Dictionary(Of String, List(Of Double))
        For Each row In Rows("tests/fixtures/samples.tsv")
            If Not lists.ContainsKey(row(0)) Then lists(row(0)) = New List(Of Double)
            lists(row(0)).Add(Number(row(2)))
        Next
        For Each pair In lists
            Samples(pair.Key) = pair.Value.ToArray()
        Next
        Samples("empty") = New Double() {}
    End Sub

    Private Function Bound(row As String(), isFloat As Boolean) As Double
        Return Number(row(11)) * Math.ScaleB(1.0, If(isFloat, -23, -52)) * Number(row(10))
    End Function

    Private Function Close(actual As Double, row As String(), isFloat As Boolean) As Boolean
        Dim oracle As Double = Number(row(8))
        Return actual = oracle OrElse (Double.IsNaN(actual) AndAlso Double.IsNaN(oracle)) OrElse Math.Abs(actual - oracle) <= Bound(row, isFloat)
    End Function

    Private Function Slices(row As String()) As List(Of Double())
        Dim names As String = row(1).Split("/"c)(0)
        Return names.Split("+"c).Select(Function(n) Samples(n)).ToList()
    End Function

    Private Function Field(row As String()) As String
        Return row(1).Split("/"c)(1)
    End Function

    Private Function Options(row As String()) As List(Of Double)
        Return row.Skip(2).Take(5).Where(Function(v) v <> "-").Select(AddressOf Number).ToList()
    End Function

    ' Form 1: numbers only (Double). Form 2: Single. Form 3: array result. Form 4: structure. Form 5: rejected input.
    Private Sub Replay(file As String, isFloat As Boolean)
        Dim count As Integer = 0
        For Each row In Rows("tests/fixtures/" & file)
            Dim name As String = row(0)
            If name <> "mean" AndAlso name <> "rank" AndAlso name <> "mann_whitney" Then Continue For
            If isFloat AndAlso name <> "mean" Then Continue For
            Dim at As String = file & ": " & String.Join(" ", row)
            Dim data As List(Of Double()) = Slices(row)
            Try
                Dim actual As Double
                If name = "mean" AndAlso isFloat Then
                    actual = Stats.Mean(data(0).Select(Function(v) CSng(v)).ToArray())
                ElseIf name = "mean" Then
                    actual = Stats.Mean(CType(data(0).Clone(), Double()))
                ElseIf name = "rank" Then
                    Dim ranks(data(0).Length - 1) As Double
                    Dim order(data(0).Length - 1) As UIntPtr
                    Stats.Rank(CType(data(0).Clone(), Double()), CInt(Options(row)(0)), order, ranks)
                    actual = ranks(CInt(Field(row)))
                Else
                    Dim o As List(Of Double) = Options(row)
                    Dim size As Integer = data(0).Length + data(1).Length
                    Dim scratch(size * size + 3 * size + 7) As Double
                    Dim result As TestResult = Stats.MannWhitney(data(0), data(1), CInt(o(0)), CInt(o(1)), CInt(o(2)), scratch)
                    actual = If(Field(row) = "statistic", result.Statistic, result.PValue)
                End If
                Require(row(7) = "-", at & " expected an error")
                Require(Close(actual, row, isFloat), at & " got " & actual.ToString(CultureInfo.InvariantCulture))
            Catch failure As StatsException
                Dim expected As String = If(failure.Kind = StatsErrorKind.InvalidInput, "InvalidInput:" & failure.Field, If(failure.Kind = StatsErrorKind.NoValue, "NoValue", "other"))
                Require(row(7) = expected, at & " got " & failure.Message)
                Require(failure.Reason.Length > 0, at & " reason")
            End Try
            count += 1
        Next
        Require(count > If(isFloat, 10, 20), file & ": rows " & count)
        Console.WriteLine(file & ": " & count & " rows checked")
    End Sub

    Private Sub Errors()
        Dim caught As StatsException = Nothing
        Try
            Stats.Mean(New Double() {Double.NaN})
        Catch failure As StatsException
            caught = failure
        End Try
        Require(caught IsNot Nothing, "no exception for NaN input")
        If caught IsNot Nothing Then
            Require(caught.Kind = StatsErrorKind.InvalidInput AndAlso caught.Field = "data" AndAlso caught.Reason.Length > 0, "kind and field")
        End If
        Require(Stats.Mean(New Double() {1, 2, 3}) = 2, "the process continues after an error")
        Console.WriteLine("Errors: ok")
    End Sub

    ' Each function name of the page exists in the assembly.
    Private Sub PageNames()
        Dim text As String = File.ReadAllText("vb/README.md")
        Dim methods As HashSet(Of String) = GetType(Stats).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name).ToHashSet()
        Dim count As Integer = 0
        For Each m As Match In Regex.Matches(text, "^### (\w+)\s*$", RegexOptions.Multiline)
            Require(methods.Contains(m.Groups(1).Value), "the page names " & m.Groups(1).Value & ", the assembly has no such method")
            count += 1
        Next
        Require(count > 50, "page function sections " & count)
        Console.WriteLine("Page: " & count & " function names found")
    End Sub

    Function Main(args As String()) As Integer
        Try
            LoadSamples()
            Replay("values.tsv", False)
            Replay("values_f32.tsv", True)
            Errors()
            PageNames()
        Catch e As Exception
            Console.Error.WriteLine("FAIL: " & e.ToString())
            Return 1
        End Try
        Console.WriteLine(If(failures = 0, "Visual Basic tests: ok", failures & " failures"))
        Return If(failures = 0, 0, 1)
    End Function
End Module
