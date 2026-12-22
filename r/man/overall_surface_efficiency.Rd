\name{overall_surface_efficiency}
\alias{overall_surface_efficiency}
\alias{overall_surface_efficiency_f32}
\title{overall_surface_efficiency}
\description{
Tells how well a base surface and all its fins transfer heat together.
}
\usage{
overall_surface_efficiency(fin_efficiency, fin_area, total_area)
overall_surface_efficiency_f32(fin_efficiency, fin_area, total_area)
}
\arguments{
\item{fin_efficiency}{Input of overall_surface_efficiency. See the README for its unit and limits.}
\item{fin_area}{Input of overall_surface_efficiency. See the README for its unit and limits.}
\item{total_area}{Input of overall_surface_efficiency. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
