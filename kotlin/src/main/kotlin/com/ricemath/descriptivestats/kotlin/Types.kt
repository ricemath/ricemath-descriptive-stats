// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.descriptivestats.kotlin

import com.ricemath.descriptivestats.SketchQuantile as JSketch
import com.ricemath.descriptivestats.Stats as JStats
import com.ricemath.descriptivestats.StatsException as JException

/** The error of a failed calculation. */
typealias StatsException = JException

/** The kind of an error. */
typealias ErrorKind = JException.Kind

/** A quantile of a sketch with the flag `boundHolds`. */
typealias SketchQuantileValue = JSketch

/** The result record `AdK`; read its fields by name. */
typealias AdK = JStats.AdK

/** The result record `AdKF32`; read its fields by name. */
typealias AdKF32 = JStats.AdKF32

/** The result record `AnovaResult`; read its fields by name. */
typealias AnovaResult = JStats.AnovaResult

/** The result record `AnovaResultF32`; read its fields by name. */
typealias AnovaResultF32 = JStats.AnovaResultF32

/** The result record `Band`; read its fields by name. */
typealias Band = JStats.Band

/** The result record `BandF32`; read its fields by name. */
typealias BandF32 = JStats.BandF32

/** The result record `BartlettResult`; read its fields by name. */
typealias BartlettResult = JStats.BartlettResult

/** The result record `BartlettResultF32`; read its fields by name. */
typealias BartlettResultF32 = JStats.BartlettResultF32

/** The result record `Categorical`; read its fields by name. */
typealias Categorical = JStats.Categorical

/** The result record `CategoricalF32`; read its fields by name. */
typealias CategoricalF32 = JStats.CategoricalF32

/** The result record `CensoredKendall`; read its fields by name. */
typealias CensoredKendall = JStats.CensoredKendall

/** The result record `CensoredKendallF32`; read its fields by name. */
typealias CensoredKendallF32 = JStats.CensoredKendallF32

/** The result record `FTestResult`; read its fields by name. */
typealias FTestResult = JStats.FTestResult

/** The result record `FTestResultF32`; read its fields by name. */
typealias FTestResultF32 = JStats.FTestResultF32

/** The result record `FitSummary`; read its fields by name. */
typealias FitSummary = JStats.FitSummary

/** The result record `FitSummaryF32`; read its fields by name. */
typealias FitSummaryF32 = JStats.FitSummaryF32

/** The result record `GroupComparison`; read its fields by name. */
typealias GroupComparison = JStats.GroupComparison

/** The result record `GroupComparisonF32`; read its fields by name. */
typealias GroupComparisonF32 = JStats.GroupComparisonF32

/** The result record `Interval`; read its fields by name. */
typealias Interval = JStats.Interval

/** The result record `IntervalF32`; read its fields by name. */
typealias IntervalF32 = JStats.IntervalF32

/** The result record `KaplanMeier`; read its fields by name. */
typealias KaplanMeier = JStats.KaplanMeier

/** The result record `KaplanMeierF32`; read its fields by name. */
typealias KaplanMeierF32 = JStats.KaplanMeierF32

/** The result record `KaplanMeierMean`; read its fields by name. */
typealias KaplanMeierMean = JStats.KaplanMeierMean

/** The result record `KaplanMeierMeanF32`; read its fields by name. */
typealias KaplanMeierMeanF32 = JStats.KaplanMeierMeanF32

/** The result record `KruskalWallisResult`; read its fields by name. */
typealias KruskalWallisResult = JStats.KruskalWallisResult

/** The result record `KruskalWallisResultF32`; read its fields by name. */
typealias KruskalWallisResultF32 = JStats.KruskalWallisResultF32

/** The result record `LeveneResult`; read its fields by name. */
typealias LeveneResult = JStats.LeveneResult

/** The result record `LeveneResultF32`; read its fields by name. */
typealias LeveneResultF32 = JStats.LeveneResultF32

/** The result record `LineFit`; read its fields by name. */
typealias LineFit = JStats.LineFit

/** The result record `LineFitF32`; read its fields by name. */
typealias LineFitF32 = JStats.LineFitF32

/** The result record `Logrank`; read its fields by name. */
typealias Logrank = JStats.Logrank

/** The result record `LogrankF32`; read its fields by name. */
typealias LogrankF32 = JStats.LogrankF32

/** The result record `OriginFit`; read its fields by name. */
typealias OriginFit = JStats.OriginFit

/** The result record `OriginFitF32`; read its fields by name. */
typealias OriginFitF32 = JStats.OriginFitF32

/** The result record `PairedComparison`; read its fields by name. */
typealias PairedComparison = JStats.PairedComparison

/** The result record `PairedComparisonF32`; read its fields by name. */
typealias PairedComparisonF32 = JStats.PairedComparisonF32

/** The result record `Ratio`; read its fields by name. */
typealias Ratio = JStats.Ratio

/** The result record `RatioF32`; read its fields by name. */
typealias RatioF32 = JStats.RatioF32

/** The result record `SampleSummary`; read its fields by name. */
typealias SampleSummary = JStats.SampleSummary

/** The result record `SampleSummaryF32`; read its fields by name. */
typealias SampleSummaryF32 = JStats.SampleSummaryF32

/** The result record `SketchQuantile`; read its fields by name. */
typealias SketchQuantile = JStats.SketchQuantile

/** The result record `SketchQuantileF32`; read its fields by name. */
typealias SketchQuantileF32 = JStats.SketchQuantileF32

/** The result record `TTestResult`; read its fields by name. */
typealias TTestResult = JStats.TTestResult

/** The result record `TTestResultF32`; read its fields by name. */
typealias TTestResultF32 = JStats.TTestResultF32

/** The result record `TestResult`; read its fields by name. */
typealias TestResult = JStats.TestResult

/** The result record `TestResultF32`; read its fields by name. */
typealias TestResultF32 = JStats.TestResultF32

/** The result record `TheilSen`; read its fields by name. */
typealias TheilSen = JStats.TheilSen

/** The result record `TheilSenF32`; read its fields by name. */
typealias TheilSenF32 = JStats.TheilSenF32
