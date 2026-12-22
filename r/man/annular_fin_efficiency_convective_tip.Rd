\name{annular_fin_efficiency_convective_tip}
\alias{annular_fin_efficiency_convective_tip}
\alias{annular_fin_efficiency_convective_tip_f32}
\title{annular_fin_efficiency_convective_tip}
\description{
Tells how well a ring-shaped fin uses its two faces to transfer heat.
}
\usage{
annular_fin_efficiency_convective_tip(inner_mr, outer_mr, tip_parameter)
annular_fin_efficiency_convective_tip_f32(inner_mr, outer_mr, tip_parameter)
}
\arguments{
\item{inner_mr}{Input of annular_fin_efficiency_convective_tip. See the README for its unit and limits.}
\item{outer_mr}{Input of annular_fin_efficiency_convective_tip. See the README for its unit and limits.}
\item{tip_parameter}{Input of annular_fin_efficiency_convective_tip. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
