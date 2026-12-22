\name{pin_fin_efficiency_adiabatic_tip}
\alias{pin_fin_efficiency_adiabatic_tip}
\alias{pin_fin_efficiency_adiabatic_tip_f32}
\title{pin_fin_efficiency_adiabatic_tip}
\description{
Tells how well a cylindrical pin fin transfers heat with a insulated tip.
}
\usage{
pin_fin_efficiency_adiabatic_tip(ml)
pin_fin_efficiency_adiabatic_tip_f32(ml)
}
\arguments{
\item{ml}{Input of pin_fin_efficiency_adiabatic_tip. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
