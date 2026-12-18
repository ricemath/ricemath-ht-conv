\name{seban_shimazaki_nusselt}
\alias{seban_shimazaki_nusselt}
\alias{seban_shimazaki_nusselt_f32}
\title{seban_shimazaki_nusselt}
\description{
Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.
}
\usage{
seban_shimazaki_nusselt(pe)
seban_shimazaki_nusselt_f32(pe)
}
\arguments{
\item{pe}{Input of seban_shimazaki_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
