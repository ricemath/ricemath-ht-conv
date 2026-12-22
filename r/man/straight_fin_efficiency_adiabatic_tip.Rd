\name{straight_fin_efficiency_adiabatic_tip}
\alias{straight_fin_efficiency_adiabatic_tip}
\alias{straight_fin_efficiency_adiabatic_tip_f32}
\title{straight_fin_efficiency_adiabatic_tip}
\description{
Tells how well a thin straight fin transfers heat with a insulated tip.
}
\usage{
straight_fin_efficiency_adiabatic_tip(ml)
straight_fin_efficiency_adiabatic_tip_f32(ml)
}
\arguments{
\item{ml}{Input of straight_fin_efficiency_adiabatic_tip. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
