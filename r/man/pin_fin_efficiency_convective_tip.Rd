\name{pin_fin_efficiency_convective_tip}
\alias{pin_fin_efficiency_convective_tip}
\alias{pin_fin_efficiency_convective_tip_f32}
\title{pin_fin_efficiency_convective_tip}
\description{
Tells how well a cylindrical pin fin transfers heat with a convective tip.
}
\usage{
pin_fin_efficiency_convective_tip(ml, tip_parameter)
pin_fin_efficiency_convective_tip_f32(ml, tip_parameter)
}
\arguments{
\item{ml}{Input of pin_fin_efficiency_convective_tip. See the README for its unit and limits.}
\item{tip_parameter}{Input of pin_fin_efficiency_convective_tip. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
